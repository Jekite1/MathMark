export interface Snippet {
  id: string;
  label: string;
  hint: string;
  code: string;
}

export interface SnippetGroup {
  title: string;
  items: Snippet[];
}

export const SNIPPET_GROUPS: SnippetGroup[] = [
  {
    title: "Hydraulics",
    items: [
      {
        id: "weir",
        label: "Broad-crested weir",
        hint: "Q = μ·b·√(2g)·H^(3/2)",
        code: "`b = 12.5 m`\n`H = 2.4 m`\n`mu = 0.385`\n`g = 9.81 m/s^2`\n`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`\n",
      },
      {
        id: "pipe-q",
        label: "Pipe discharge",
        hint: "Q = v·A",
        code: "`d = 0.2 m`\n`v = 1.5 m/s`\n`A = pi * d^2 / 4`\n`Q = v * A -> L/s`\n",
      },
      {
        id: "reynolds",
        label: "Reynolds number",
        hint: "Re = v·d/ν",
        code: "`v = 1.5 m/s`\n`d = 0.2 m`\n`nu = 1.0e-6 m^2/s`\n`Re = v * d / nu`\n",
      },
      {
        id: "darcy",
        label: "Darcy–Weisbach loss",
        hint: "h = λ·(L/d)·v²/(2g)",
        code: "`lambda = 0.02`\n`L = 100 m`\n`d = 0.2 m`\n`v = 1.5 m/s`\n`g = 9.81 m/s^2`\n`h = lambda * (L / d) * v^2 / (2 * g)`\n",
      },
      {
        id: "manning",
        label: "Manning velocity",
        hint: "v = (1/n)·R^(2/3)·i^(1/2)",
        code: "`n = 0.013`\n`R = 0.4 m`\n`i = 0.002`\n`v = (1 / n) * R^(2/3) * i^(1/2)`\n",
      },
      {
        id: "orifice",
        label: "Orifice discharge",
        hint: "Q = Cd·A·√(2gH)",
        code: "`Cd = 0.62`\n`d = 0.1 m`\n`g = 9.81 m/s^2`\n`H = 2 m`\n`A = pi * d^2 / 4`\n`Q = Cd * A * sqrt(2 * g * H) -> L/s`\n",
      },
      {
        id: "pump",
        label: "Pump shaft power",
        hint: "P = ρ·g·Q·H/η",
        code: "`rho = 1000 kg/m^3`\n`g = 9.81 m/s^2`\n`Q = 0.05 m^3/s`\n`H = 20 m`\n`eta = 0.75`\n`P = rho * g * Q * H / eta -> kW`\n",
      },
      {
        id: "hydrostatic",
        label: "Hydrostatic pressure",
        hint: "p = ρ·g·h",
        code: "`rho = 1000 kg/m^3`\n`g = 9.81 m/s^2`\n`h = 5 m`\n`p = rho * g * h -> kPa`\n",
      },
      {
        id: "critical-depth",
        label: "Critical depth (rect.)",
        hint: "y_c = (q²/g)^(1/3)",
        code: "`q = 1.5 m^2/s`\n`g = 9.81 m/s^2`\n`y_c = (q^2 / g)^(1/3) -> m`\n",
      },
    ],
  },
  {
    title: "Geometry",
    items: [
      {
        id: "circle-area",
        label: "Circle area & perimeter",
        hint: "A = πd²/4, C = πd",
        code: "`d = 2 m`\n`A = pi * d^2 / 4`\n`C = pi * d`\n",
      },
      {
        id: "heron",
        label: "Heron's formula",
        hint: "A = √(p(p−a)(p−b)(p−c))",
        code: "`a = 3 m`\n`b = 4 m`\n`c = 5 m`\n`p = (a + b + c) / 2`\n`A = sqrt(p * (p - a) * (p - b) * (p - c))`\n",
      },
      {
        id: "rectangle",
        label: "Rectangle",
        hint: "A = a·b, P = 2(a+b)",
        code: "`a = 4 m`\n`b = 3 m`\n`A = a * b`\n`P = 2 * (a + b)`\n",
      },
      {
        id: "trapezoid",
        label: "Trapezoid area",
        hint: "A = (a+b)/2·h",
        code: "`a = 4 m`\n`b = 6 m`\n`h = 3 m`\n`A = (a + b) / 2 * h`\n",
      },
      {
        id: "cylinder",
        label: "Cylinder volume",
        hint: "V = πr²h",
        code: "`r = 0.5 m`\n`h = 2 m`\n`V = pi * r^2 * h`\n",
      },
      {
        id: "cone",
        label: "Cone volume",
        hint: "V = πr²h/3",
        code: "`r = 0.5 m`\n`h = 1.5 m`\n`V = pi * r^2 * h / 3`\n",
      },
      {
        id: "sphere",
        label: "Sphere volume & area",
        hint: "V = 4πr³/3, A = 4πr²",
        code: "`r = 0.5 m`\n`V = 4 * pi * r^3 / 3`\n`A = 4 * pi * r^2`\n",
      },
    ],
  },
  {
    title: "Physics",
    items: [
      {
        id: "newton2",
        label: "Newton's second law",
        hint: "F = m·a",
        code: "`m = 10 kg`\n`a = 2 m/s^2`\n`F = m * a -> N`\n",
      },
      {
        id: "kinetic",
        label: "Kinetic energy",
        hint: "E = m·v²/2",
        code: "`m = 10 kg`\n`v = 5 m/s`\n`E = m * v^2 / 2 -> J`\n",
      },
      {
        id: "potential",
        label: "Potential energy",
        hint: "E = m·g·h",
        code: "`m = 10 kg`\n`g = 9.81 m/s^2`\n`h = 5 m`\n`E = m * g * h -> J`\n",
      },
      {
        id: "work",
        label: "Work & mechanical power",
        hint: "W = F·s, P = W/t",
        code: "`F = 100 N`\n`s = 10 m`\n`t = 5 s`\n`W = F * s`\n`P = W / t -> W`\n",
      },
      {
        id: "density",
        label: "Density",
        hint: "ρ = m/V",
        code: "`m = 2 kg`\n`V = 0.002 m^3`\n`rho = m / V -> kg/m^3`\n",
      },
      {
        id: "pressure",
        label: "Pressure",
        hint: "p = F/A",
        code: "`F = 500 N`\n`A = 0.05 m^2`\n`p = F / A -> kPa`\n",
      },
      {
        id: "ohm",
        label: "Ohm's law",
        hint: "U = I·R",
        code: "`I = 2 A`\n`R = 12 Ohm`\n`U = I * R -> V`\n",
      },
      {
        id: "electric-power",
        label: "Electric power",
        hint: "P = U·I",
        code: "`U = 220 V`\n`I = 5 A`\n`P = U * I -> W`\n",
      },
      {
        id: "heat",
        label: "Heat / cooling load",
        hint: "Q = m·c·ΔT",
        code: "`m = 2 kg`\n`c = 4186 J/kg/K`\n`T1 = 20 °C`\n`T2 = 80 °C`\n`dT = T2 - T1`\n`Q = m * c * dT -> kJ`\n",
      },
    ],
  },
  {
    title: "Math & finance",
    items: [
      {
        id: "quadratic",
        label: "Quadratic roots",
        hint: "x = (−b ± √D)/(2a)",
        code: "`a = 1`\n`b = -5`\n`c = 6`\n`D = b^2 - 4 * a * c`\n`x1 = (-b + sqrt(D)) / (2 * a)`\n`x2 = (-b - sqrt(D)) / (2 * a)`\n",
      },
      {
        id: "percent",
        label: "Percentage change",
        hint: "(new − old)/old · 100%",
        code: "`old = 120`\n`new = 150`\n`change = (new - old) / old * 100`\n",
      },
      {
        id: "compound",
        label: "Compound interest",
        hint: "FV = P·(1+r/n)^(nt)",
        code: "`P = 1000`\n`r = 0.06`\n`n = 12`\n`t = 5`\n`FV = P * (1 + r / n)^(n * t)`\n",
      },
      {
        id: "mean-sd",
        label: "Mean of three values",
        hint: "x̄ = (a+b+c)/3",
        code: "`a = 2.1`\n`b = 2.4`\n`c = 2.7`\n`mean = (a + b + c) / 3`\n",
      },
    ],
  },
  {
    title: "Tables & plots",
    items: [
      {
        id: "sweep-table",
        label: "Generated sweep table",
        hint: "@table with grouped headers",
        code: "`g = 9.81 m/s^2`\n`D = 0.2 m`\n\n@table(sweep, H = 0..2 m step 0.5) {\n  group \"Velocity\" {\n    v = sqrt(2 * g * H) -> m/s\n  }\n  group \"Discharge\" {\n    Q = (pi * D^2 / 4) * sqrt(2 * g * H) -> L/s\n  }\n}\n",
      },
      {
        id: "plot-expr",
        label: "Plot of an expression",
        hint: "@plot(expr, x = a..b unit)",
        code: "@plot(2 * x^2 + 1, x = 0..3)\n",
      },
      {
        id: "plot-table",
        label: "Plot from a table",
        hint: "@plot(table(name), x = col, y = col)",
        code: "`g = 9.81 m/s^2`\n`b = 12.5 m`\n`mu = 0.385`\n\n@table(q_h, H = 0..3 m step 0.5) {\n  Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s\n}\n\n@plot(table(q_h), x = H, y = Q)\n",
      },
    ],
  },
];
