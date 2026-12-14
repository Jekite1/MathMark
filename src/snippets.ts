export interface Snippet {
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
        label: "Weir discharge",
        hint: "Q = μ·b·√(2g)·H^(3/2)",
        code: "`b = 12.5 m`\n`H = 2.4 m`\n`mu = 0.385`\n`g = 9.81 m/s^2`\n`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`\n",
      },
      {
        label: "Pipe discharge",
        hint: "Q = v·A",
        code: "`d = 0.2 m`\n`v = 1.5 m/s`\n`A = pi * d^2 / 4`\n`Q = v * A -> L/s`\n",
      },
      {
        label: "Reynolds number",
        hint: "Re = v·d/ν",
        code: "`v = 1.5 m/s`\n`d = 0.2 m`\n`nu = 1.0e-6 m^2/s`\n`Re = v * d / nu`\n",
      },
      {
        label: "Darcy–Weisbach loss",
        hint: "h = λ·(L/d)·v²/(2g)",
        code: "`lambda = 0.02`\n`L = 100 m`\n`d = 0.2 m`\n`v = 1.5 m/s`\n`g = 9.81 m/s^2`\n`h = lambda * (L / d) * v^2 / (2 * g)`\n",
      },
      {
        label: "Manning velocity",
        hint: "v = (1/n)·R^(2/3)·i^(1/2)",
        code: "`n = 0.013`\n`R = 0.4 m`\n`i = 0.002`\n`v = (1 / n) * R^(2/3) * i^(1/2) -> m/s`\n",
      },
    ],
  },
  {
    title: "Geometry",
    items: [
      {
        label: "Circle area",
        hint: "A = π·d²/4",
        code: "`d = 2 m`\n`A = pi * d^2 / 4`\n",
      },
      {
        label: "Heron's formula",
        hint: "A = √(p(p−a)(p−b)(p−c))",
        code: "`a = 3 m`\n`b = 4 m`\n`c = 5 m`\n`p = (a + b + c) / 2`\n`A = sqrt(p * (p - a) * (p - b) * (p - c))`\n",
      },
      {
        label: "Cylinder volume",
        hint: "V = πr²h",
        code: "`r = 0.5 m`\n`h = 2 m`\n`V = pi * r^2 * h`\n",
      },
    ],
  },
  {
    title: "Physics",
    items: [
      {
        label: "Newton's second law",
        hint: "F = m·a",
        code: "`m = 10 kg`\n`a = 2 m/s^2`\n`F = m * a`\n",
      },
      {
        label: "Kinetic energy",
        hint: "E = m·v²/2",
        code: "`m = 10 kg`\n`v = 5 m/s`\n`E = m * v^2 / 2`\n",
      },
      {
        label: "Mechanical power",
        hint: "P = F·v",
        code: "`F = 100 N`\n`v = 2.5 m/s`\n`P = F * v -> W`\n",
      },
      {
        label: "Hydrostatic pressure",
        hint: "p = ρ·g·h",
        code: "`rho = 1000 kg/m^3`\n`g = 9.81 m/s^2`\n`h = 5 m`\n`p = rho * g * h -> kPa`\n",
      },
    ],
  },
  {
    title: "Tables & plots",
    items: [
      {
        label: "Generated sweep table",
        hint: "@table with a group header",
        code: "`g = 9.81 m/s^2`\n`D = 0.2 m`\n\n@table(sweep, H = 0..2 m step 0.5) {\n  group \"Velocity\" {\n    v = sqrt(2 * g * H) -> m/s\n  }\n  group \"Discharge\" {\n    Q = (pi * D^2 / 4) * sqrt(2 * g * H) -> L/s\n  }\n}\n",
      },
      {
        label: "Plot of a function",
        hint: "@plot(expr, x = a..b unit)",
        code: "@plot(2 * x^2 + 1, x = 0..3)\n",
      },
    ],
  },
];
