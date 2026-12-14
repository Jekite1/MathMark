//! Reactive dependency graph (DAG): topological order, cycle detection, and
//! dirty propagation. Pure logic with no dependencies; nodes are identified by
//! string keys (variable names, cell references, etc.).

use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    Cycle { nodes: Vec<String> },
    UnknownDependency { node: String, dep: String },
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphError::Cycle { nodes } => write!(f, "circular dependency: {}", nodes.join(" -> ")),
            GraphError::UnknownDependency { node, dep } => {
                write!(f, "node '{node}' depends on unknown node '{dep}'")
            }
        }
    }
}
impl std::error::Error for GraphError {}

/// A directed graph of dependencies. Each node depends on zero or more other
/// nodes (its inputs); a node is recomputed after its inputs change.
#[derive(Default)]
pub struct Graph {
    deps: HashMap<String, HashSet<String>>,
}

impl Graph {
    pub fn new() -> Self {
        Graph::default()
    }

    /// Add a node (if not already present).
    pub fn add_node(&mut self, id: impl Into<String>) {
        self.deps.entry(id.into()).or_default();
    }

    /// Set the dependencies of `id`; every dependency must already exist.
    pub fn set_dependencies(
        &mut self,
        id: impl Into<String>,
        deps: impl IntoIterator<Item = String>,
    ) -> Result<(), GraphError> {
        let id = id.into();
        let deps: HashSet<String> = deps.into_iter().collect();
        for dep in &deps {
            if !self.deps.contains_key(dep) {
                return Err(GraphError::UnknownDependency {
                    node: id.clone(),
                    dep: dep.clone(),
                });
            }
        }
        self.deps.insert(id, deps);
        Ok(())
    }

    /// Nodes in dependency order (dependencies before their dependents).
    pub fn topological_order(&self) -> Result<Vec<String>, GraphError> {
        let mut in_degree: HashMap<&str, usize> =
            self.deps.keys().map(|k| (k.as_str(), 0usize)).collect();
        let mut dependents: HashMap<&str, Vec<&str>> = HashMap::new();
        for (node, deps) in &self.deps {
            for dep in deps {
                *in_degree.entry(node.as_str()).or_insert(0) += 1;
                dependents
                    .entry(dep.as_str())
                    .or_default()
                    .push(node.as_str());
            }
        }

        let mut ready: Vec<&str> = in_degree
            .iter()
            .filter(|(_, d)| **d == 0)
            .map(|(n, _)| *n)
            .collect();
        let mut order = Vec::with_capacity(self.deps.len());
        while !ready.is_empty() {
            // Deterministic choice among independent nodes.
            ready.sort_unstable();
            let node = ready.remove(0);
            order.push(node.to_string());
            if let Some(deps) = dependents.get(node) {
                for &dep in deps {
                    if let Some(d) = in_degree.get_mut(dep) {
                        *d -= 1;
                        if *d == 0 {
                            ready.push(dep);
                        }
                    }
                }
            }
        }

        if order.len() != self.deps.len() {
            let cycle: Vec<String> = in_degree
                .iter()
                .filter(|(_, d)| **d > 0)
                .map(|(n, _)| n.to_string())
                .collect();
            return Err(GraphError::Cycle { nodes: cycle });
        }
        Ok(order)
    }

    /// All nodes transitively affected by `changed` (including `changed`),
    /// returned in a valid recomputation order.
    pub fn affected(&self, changed: &[String]) -> Vec<String> {
        let dependents = self.dependents_map();
        let mut visited: HashSet<&str> = HashSet::new();
        let mut stack: Vec<&str> = changed.iter().map(|s| s.as_str()).collect();
        while let Some(node) = stack.pop() {
            if !visited.insert(node) {
                continue;
            }
            if let Some(ds) = dependents.get(node) {
                stack.extend(ds.iter().copied());
            }
        }

        let order = self.topological_order().unwrap_or_default();
        let mut affected: Vec<String> = visited.iter().map(|s| s.to_string()).collect();
        affected.sort_by_key(|n| order.iter().position(|x| x == n).unwrap_or(usize::MAX));
        affected
    }

    /// Direct dependencies of `id`, sorted for deterministic display.
    pub fn dependencies_of(&self, id: &str) -> Vec<String> {
        let mut deps: Vec<String> = self
            .deps
            .get(id)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default();
        deps.sort();
        deps
    }

    fn dependents_map(&self) -> HashMap<&str, Vec<&str>> {
        let mut dependents: HashMap<&str, Vec<&str>> = HashMap::new();
        for (node, deps) in &self.deps {
            for dep in deps {
                dependents
                    .entry(dep.as_str())
                    .or_default()
                    .push(node.as_str());
            }
        }
        dependents
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn topological_order_respects_dependencies() {
        let mut g = Graph::new();
        for n in ["a", "b", "c", "d"] {
            g.add_node(n);
        }
        g.set_dependencies("b", ids(&["a"])).unwrap();
        g.set_dependencies("c", ids(&["a", "b"])).unwrap();
        g.set_dependencies("d", ids(&["c"])).unwrap();
        assert_eq!(g.topological_order().unwrap(), ids(&["a", "b", "c", "d"]));
    }

    #[test]
    fn detects_cycle() {
        let mut g = Graph::new();
        g.add_node("a");
        g.add_node("b");
        g.set_dependencies("a", ids(&["b"])).unwrap();
        g.set_dependencies("b", ids(&["a"])).unwrap();
        assert!(matches!(
            g.topological_order(),
            Err(GraphError::Cycle { .. })
        ));
    }

    #[test]
    fn unknown_dependency_is_an_error() {
        let mut g = Graph::new();
        g.add_node("a");
        assert!(matches!(
            g.set_dependencies("a", ids(&["missing"])),
            Err(GraphError::UnknownDependency { .. })
        ));
    }

    #[test]
    fn affected_propagates_transitively() {
        let mut g = Graph::new();
        for n in ["a", "b", "c"] {
            g.add_node(n);
        }
        g.set_dependencies("b", ids(&["a"])).unwrap();
        g.set_dependencies("c", ids(&["b"])).unwrap();
        assert_eq!(g.affected(&ids(&["a"])), ids(&["a", "b", "c"]));
    }

    #[test]
    fn affected_ignores_unrelated_nodes() {
        let mut g = Graph::new();
        for n in ["a", "b", "x"] {
            g.add_node(n);
        }
        g.set_dependencies("b", ids(&["a"])).unwrap();
        assert_eq!(g.affected(&ids(&["a"])), ids(&["a", "b"]));
    }
}
