# JSON Parser

A very simple JSON lexer and parser written in Rust, inspired by this [article](https://build-your-own.org/blog/20231108_1week/) for simple projects to work on.

There are two main modules in this project, `tokens` for lexing the raw characters into lexemes and then `parser` for parsing the lexemes into JSON values using recursive descent.

## Example

An example has been provided in the `tests` directory. The program can be run with:

```bash
cargo run -- --file tests/random.json
```

It will print out the syntax tree for the given JSON.
