# BXZ Language 1.4.2

## Program structure

A source file contains one or more units. A unit starts with `unit NAME` and ends with `seal`.

```bxz
unit hello
  emit << "Hello from BXZ!"
seal
```

## Statements

### Variables

```bxz
unit variables
  hold name := "BoxZero"
  hold release := 1.4
  emit << name
  emit << release
seal
```

`hold` accepts a string literal, numeric literal, or a previously defined variable. Variables are local to the current unit and are case-sensitive.

### Output

`emit << VALUE` prints a string, number, or variable value followed by a newline.

## Comments

A `#` character begins a comment that continues to the end of the line.

## Strings

Strings use double quotes. Supported escapes are `\\n`, `\\r`, `\\t`, `\\"`, and `\\\\`.

## Diagnostics

Lexer and parser diagnostics include line and column positions. Runtime diagnostics identify the line containing an invalid variable reference.

## Current language limits

Version 1.4.2 is an interpreter foundation. It does not yet implement arithmetic expressions, functions, imports, conditionals, loops, classes, or a bytecode/ native compiler backend.
