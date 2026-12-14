import type { Pill } from "./types";

export const FUNCTIONS = [
  "sqrt",
  "sin",
  "cos",
  "tan",
  "exp",
  "ln",
  "log",
  "abs",
];

export const UNITS = [
  "m",
  "kg",
  "s",
  "A",
  "K",
  "mol",
  "cd",
  "g",
  "t",
  "km",
  "cm",
  "mm",
  "min",
  "h",
  "L",
  "N",
  "Pa",
  "kPa",
  "MPa",
  "J",
  "kJ",
  "W",
  "kW",
  "Hz",
  "V",
  "Ohm",
  "°C",
  "°F",
  "degC",
  "degF",
];

const UNIT_SET = new Set(UNITS);
const FUNCTION_SET = new Set(FUNCTIONS);

function isIdentStart(ch: string): boolean {
  return ch === "_" || ch === "°" || /\p{L}/u.test(ch);
}

function isIdentPart(ch: string): boolean {
  return ch === "_" || /\p{L}|\p{N}/u.test(ch);
}

function isDigit(ch: string): boolean {
  return ch >= "0" && ch <= "9";
}

function tokenizeCode(
  code: string,
  base: number,
  variables: Set<string>,
  out: Pill[],
) {
  let i = 0;
  let inUnit = false;
  let afterNumber = false;
  const push = (kind: string, start: number, end: number) => {
    if (end > start) out.push({ kind, start: base + start, end: base + end });
  };
  while (i < code.length) {
    const c = code[i];
    if (c === " " || c === "\t" || c === "\n" || c === "\r") {
      i++;
      continue;
    }
    if (isDigit(c) || (c === "." && i + 1 < code.length && isDigit(code[i + 1]))) {
      const start = i;
      while (i < code.length && isDigit(code[i])) i++;
      if (i < code.length && code[i] === "." && isDigit(code[i + 1] ?? "")) {
        i++;
        while (i < code.length && isDigit(code[i])) i++;
      }
      if (i < code.length && (code[i] === "e" || code[i] === "E")) {
        let k = i + 1;
        if (k < code.length && (code[k] === "+" || code[k] === "-")) k++;
        let kk = k;
        while (kk < code.length && isDigit(code[kk])) kk++;
        if (kk > k) i = kk;
      }
      push("number", start, i);
      afterNumber = true;
      continue;
    }
    if (isIdentStart(c)) {
      const start = i;
      i++;
      while (i < code.length && isIdentPart(code[i])) i++;
      const name = code.slice(start, i);
      if (inUnit) {
        push("unit", start, i);
      } else if (afterNumber && UNIT_SET.has(name)) {
        inUnit = true;
        afterNumber = false;
        push("unit", start, i);
      } else if (FUNCTION_SET.has(name) && code.slice(i).trimStart().startsWith("(")) {
        afterNumber = false;
        push("function", start, i);
      } else if (!variables.has(name) && /^[A-Z]{1,3}\d+$/.test(name)) {
        afterNumber = false;
        push("cellref", start, i);
      } else {
        afterNumber = false;
        push("variable", start, i);
      }
      continue;
    }
    if (c === '"') {
      const start = i;
      i++;
      while (i < code.length && code[i] !== '"') i++;
      if (i < code.length) i++;
      push("string", start, i);
      afterNumber = false;
      continue;
    }
    if (c === "." && code[i + 1] === ".") {
      push("operator", i, i + 2);
      i += 2;
      afterNumber = false;
      continue;
    }
    if (c === "-" && code[i + 1] === ">") {
      push("operator", i, i + 2);
      i += 2;
      inUnit = true;
      afterNumber = false;
      continue;
    }
    if (c === "*" || c === "/" || c === "^") {
      push("operator", i, i + 1);
      i++;
      afterNumber = false;
      continue;
    }
    if (c === "+" || c === "-" || c === "=" || c === "@") {
      push("operator", i, i + 1);
      i++;
      inUnit = false;
      afterNumber = false;
      continue;
    }
    if ("()[]{},;:".includes(c)) {
      push("punct", i, i + 1);
      i++;
      inUnit = false;
      afterNumber = false;
      continue;
    }
    i++;
  }
}

/** Fast client-side pillizer so badges stay in sync while typing. */
export function quickPills(doc: string, variables: string[]): Pill[] {
  const out: Pill[] = [];
  const vars = new Set(variables);
  let offset = 0;
  let inFence = false;
  for (const line of doc.split("\n")) {
    const trimmed = line.trimStart();
    if (trimmed.startsWith("```")) {
      inFence = !inFence;
      offset += line.length + 1;
      continue;
    }
    if (!inFence) {
      let i = 0;
      while (i < line.length) {
        if (line[i] === "`" && line[i + 1] !== "`") {
          const start = i + 1;
          const end = line.indexOf("`", start);
          if (end === -1) break;
          tokenizeCode(line.slice(start, end), offset + start, vars, out);
          i = end + 1;
        } else {
          i++;
        }
      }
    }
    offset += line.length + 1;
  }
  out.sort((a, b) => a.start - b.start || a.end - b.end);
  return out;
}
