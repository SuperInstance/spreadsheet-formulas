# Changelog

## 0.2.0

- Column ranges such as `SUM(B:B)` read every row, not only the first.
- Huge ranges, very long column names, `A:`, deeply nested or very long formulas no longer hang or crash.
- `IF` evaluates only the branch it takes.
- `^` chains, `<>` and `1e3` parse.
- **`LOG(x)` is now base 10**; use `LN(x)` for the natural logarithm.
- Infinity, NaN and error cells inside ranges are errors.
- `CORRELATE` pairs values by position and reports undefined cases as errors.
- `EVOLVE` accepts 0 to 100,000 generations.
- README describes the functions as they are; the claimed circular-reference check did not exist.
- LICENSE file is MIT, matching Cargo.toml.
