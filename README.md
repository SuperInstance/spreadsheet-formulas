# Spreadsheet Formulas

**Spreadsheet Formulas** is a Rust formula engine for parsing and evaluating spreadsheet expressions — supporting arithmetic, cell references, ranges, built-in functions, and custom functions like `=EVOLVE(A1:A10, 100)`.

## Why It Matters

Spreadsheets are the world's most widely used programming language — over a billion people use Excel or Google Sheets daily. Adding formula support to any application (dashboard, reporting tool, agent UI) requires a tokenizer, parser, AST evaluator, and cell reference resolver. This crate provides the full pipeline: `tokenizer.rs` breaks text into tokens, `parser.rs` builds an AST, `evaluator.rs` computes results, `cellref.rs` resolves references, and `builtins.rs` provides standard functions (SUM, AVG, MAX, MIN, IF, LOG) and a few custom ones.

## How It Works

### Tokenization Pipeline

```text
Text → Tokenizer → Tokens → Parser → AST → Evaluator → Value
```

The tokenizer recognizes:
- Numbers: `42`, `3.14`, `1e10`
- Strings: `"hello"`
- Cell references: `A1`, `B12`, `$C$3`
- Ranges: `A1:B10`, whole columns `B:B`
- Operators: `+`, `-`, `*`, `/`, `^`, `%`, `&`, `=`, `<>`, `!=`, `>`, `<`, `>=`, `<=`
- Functions: `SUM(`, `AVG(`, `EVOLVE(`

Tokenization: **O(N)** where N = formula length.

### Parser (Recursive Descent)

The parser uses recursive descent with precedence climbing:

```text
expr   → term (('+' | '-') term)*
term   → factor (('*' | '/') factor)*
factor → number | string | cellref | range | func_call | '(' expr ')'
func   → IDENT '(' arg_list ')'
```

Operator precedence: unary `-` > `^` (power) > `*`/`/` > `+`/`-` > `&` > comparisons. As in Excel, `^` groups left to right and `-2^2` is 4. Parser complexity: **O(N)**.

A formula may hold at most 1024 tokens, nested at most 64 deep.

### AST Evaluation

The `Expr` AST type:

```text
enum Expr {
    Number(f64),
    String(String),
    Boolean(bool),
    CellRef(CellRef),
    Range(Range),
    BinaryOp { op: BinOp, left: Box<Expr>, right: Box<Expr> },
    UnaryOp { op: UnaryOp, operand: Box<Expr> },
    FunctionCall { name: String, args: Vec<Expr> },
    Percent(Box<Expr>),
}
```

Evaluation walks the AST recursively. `CellRef` lookup: **O(1)** (HashMap). Range expansion scans the stored cells, however large the range. `IF` evaluates only the branch it takes. Infinity, NaN and error cells are errors.

### Built-in Functions

| Function | Signature | Complexity |
|----------|-----------|------------|
| `SUM(range)` | Σ of numeric values | O(N) |
| `AVG(range)` | Arithmetic mean | O(N) |
| `MIN/MAX(range)` | Extremum | O(N) |
| `COUNT(range)` | Count of numeric values | O(N) |
| `LOG(x, base)` / `LN(x)` | Logarithm, base 10 unless given | O(1) |
| `CORRELATE(a, b)` | Pearson correlation; numbers must sit in the same places | O(N) |
| `EVOLVE(range, generations)` | Largest value grown by 1% per generation (not a search) | O(N + generations) |
| `BEST(range)` | Same as MAX, but an empty range is an error | O(N) |
| `SPECIES(range)` | Distinct values, to 3 decimals | O(N log N) |
| `EXHAUSTIVE(range)` | 2^(distinct values), capped at 1,000,000 | O(N log N) |
| `ENTROPY(range)` | Shannon entropy of values to 2 decimals | O(N) |
| `PARETO(range)` | Count at or above halfway from mean to max (not a Pareto front) | O(N) |

### What it does not do

A formula reads values from the `DataContext` you give it. Cells do not hold formulas here, so there is no dependency graph and no circular-reference check.

## Quick Start

```rust
use spreadsheet_formulas::{evaluate, DataContext, Parser, Value};

let mut cells = DataContext::new();
cells.insert((0, 0), Value::Number(10.0)); // A1 is (row 0, column 0)
cells.insert((1, 0), Value::Number(15.0));
cells.insert((2, 0), Value::Number(12.0));

let ast = Parser::parse_formula("=SUM(A1:A3) + 5").unwrap();
assert_eq!(evaluate(&ast, &cells), Ok(Value::Number(42.0)));
```

## API

| Module | Key Types |
|--------|-----------|
| `tokenizer` | `Token`, `tokenize(text) -> Result<Vec<Token>, String>` |
| `parser` | `Parser::parse_formula(text) -> Result<Expr, String>` |
| `ast` | `Expr`, `BinOp`, `UnaryOp` |
| `evaluator` | `evaluate(expr, ctx) -> Result<Value, String>` |
| `cellref` | `CellRef` (column, row, absolute flags) |
| `range` | `Range` (cell range or column range) |
| `builtins` | `eval_builtin(name, args)` |

## Architecture Notes

Spreadsheet Formulas provides the computation layer for agent dashboards in SuperInstance. In γ + η = C, formula evaluation drives γ (growth — computing derived metrics from raw sensor data).

See [ARCHITECTURE.md](https://github.com/SuperInstance/SuperInstance/blob/main/ARCHITECTURE.md) for dashboard architecture.

## References

1. Sestoft, P. (2014). *Spreadsheet Implementation Technology: Basics and Extensions*. MIT Press.
2. Erwig, M. et al. (2006). "Ensuring Spreadsheet Integrity with Formula Theory." *Software Engineering and Formal Methods*.
3. "Excel Specification and Limits." Microsoft Support Documentation, 2024.

## License

MIT
