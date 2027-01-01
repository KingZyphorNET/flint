<div align="center">
  <img src="../assets/branding/logo.svg" alt="Flint logo" width="150">

  # Flint

  **Syntax Specification**

  [![Status](https://img.shields.io/badge/status-early%20development-orange)](#document-status)
  [![Compiler](https://img.shields.io/badge/compiler-Rust-DEA584?logo=rust&logoColor=white)](#1-syntax-philosophy)
  [![License](https://img.shields.io/badge/license-Apache%202.0-blue)](../LICENSE)

  *A compact, expressive syntax designed for performance, security, and precision.*
</div>

---

> **Document status: Draft.**
> This document defines the proposed core syntax of Flint. The lexer and parser must follow the established rules here. Features whose semantics are not yet finalized are explicitly identified.

## Contents

- [1. Syntax philosophy](#1-syntax-philosophy)
- [2. Keyword aliases](#2-keyword-aliases)
- [3. Source file structure](#3-source-file-structure)
- [4. Lexical rules](#4-lexical-rules)
- [5. Identifiers and reserved keywords](#5-identifiers-and-reserved-keywords)
- [6. Comments](#6-comments)
- [7. Literals](#7-literals)
- [8. Variables and constants](#8-variables-and-constants)
- [9. Types and annotations](#9-types-and-annotations)
- [10. Functions](#10-functions)
- [11. Structures and enumerations](#11-structures-and-enumerations)
- [12. Modules and imports](#12-modules-and-imports)
- [13. Visibility](#13-visibility)
- [14. Expressions and operators](#14-expressions-and-operators)
- [15. Control flow](#15-control-flow)
- [16. Unsafe operations](#16-unsafe-operations)
- [17. Newlines and block termination](#17-newlines-and-block-termination)
- [18. Complete syntax example](#18-complete-syntax-example)
- [19. Initial grammar](#19-initial-grammar)
- [20. Reserved and future syntax](#20-reserved-and-future-syntax)
- [21. Syntax decisions](#21-syntax-decisions)

---

## 1. Syntax Philosophy

Flint is designed for experienced programmers who value readable, compact, and predictable code.

Its syntax should have a recognizable identity without introducing unnecessary complexity or sacrificing compiler efficiency.

### 1.1 Core principles

- **Compactness:** Frequently used language constructs should have concise forms.
- **Choice:** Where appropriate, abbreviated and fully spelled keywords should both be available.
- **Consistency:** Similar declarations and operations should follow consistent rules.
- **Explicit structure:** Code blocks should have identifiable beginnings and endings.
- **Predictability:** Syntax should minimize ambiguity and unexpected behavior.
- **Parsing efficiency:** The grammar should support reliable and efficient compiler implementation.
- **Tool compatibility:** Source code should be straightforward to analyze, format, validate, and generate.

Flint is not intended to be a beginner-focused language. Familiarity with programming concepts may be assumed, but the syntax must remain understandable.

### 1.2 General conventions

| Construct | Syntax |
|:--|:--|
| Function declaration | `fn` or `function` |
| Module declaration | `mod` or `module` |
| Import declaration | `use` or `import` |
| Return statement | `ret` or `return` |
| Constant declaration | `const` or `constant` |
| Public visibility | `pub` or `public` |
| Immutable binding | `let` |
| Mutable binding | `var` |
| Return type | `: Type` |
| Block termination | `end <block>` |
| Comment | `//# ... #//` |
| Module path | `std.io` |
| Field access | `value.field` |
| Statement termination | Newline |

Curly braces are not used to delimit ordinary code blocks in the proposed core syntax.

## 2. Keyword Aliases

Flint supports selected abbreviated and fully spelled keyword forms.

Both forms are officially valid and have identical semantics.

### 2.1 Initial alias table

| Abbreviated form | Full form | Purpose |
|:--|:--|:--|
| `fn` | `function` | Function declaration |
| `mod` | `module` | Module declaration |
| `use` | `import` | Import declaration |
| `ret` | `return` | Return statement |
| `const` | `constant` | Constant declaration |
| `pub` | `public` | Public visibility |

Other keywords retain one spelling unless a future design decision introduces an additional alias.

### 2.2 Equivalent declarations

Both examples below are valid and represent the same language structure.

**Abbreviated form**

```flint
mod application
use std.io

fn calculate(a: i32, b: i32): i32
    ret a + b
end fn
```

**Full-name form**

```flint
module application
import std.io

function calculate(a: i32, b: i32): i32
    return a + b
end function
```

### 2.3 Mixed forms

Aliases may be mixed within the same source file.

```flint
mod application
import std.io

fn calculate(a: i32, b: i32): i32
    return a + b
end fn
```

### 2.4 Compiler behavior

Aliases must map to the same internal token and language representation.

For example:

| Source spelling | Internal token |
|:--|:--|
| `fn` | `TokenKind::Fn` |
| `function` | `TokenKind::Fn` |
| `mod` | `TokenKind::Module` |
| `module` | `TokenKind::Module` |
| `use` | `TokenKind::Import` |
| `import` | `TokenKind::Import` |
| `ret` | `TokenKind::Return` |
| `return` | `TokenKind::Return` |
| `const` | `TokenKind::Const` |
| `constant` | `TokenKind::Const` |
| `pub` | `TokenKind::Public` |
| `public` | `TokenKind::Public` |

The parser must not create separate language behavior for aliases.

The original source spelling and source location should remain available for diagnostics and source formatting.

### 2.5 Alias rules

- All keyword forms are case-sensitive.
- All keyword forms are reserved.
- Aliases have identical semantics.
- Abbreviated and full-name forms may be mixed.
- A future formatter may provide a preference for abbreviated or full-name output.
- One form must not be treated as more powerful or more correct than its alias.

## 3. Source File Structure

Flint source files use the `.flint` extension.

A source file may contain:

1. An optional module declaration.
2. Import declarations.
3. Constants and type declarations.
4. Function declarations.
5. Other supported top-level declarations.

### 3.1 Example

```flint
mod application
use std.io

const APPLICATION_NAME: String = "Flint"

pub fn main(): i32
    io.println(APPLICATION_NAME)
    ret 0
end fn
```

The module declaration, when present, appears before imports and other top-level declarations.

The relationship between source file paths, packages, and modules is defined separately in the dependency design.

## 4. Lexical Rules

The lexer converts source characters into tokens consumed by the parser.

It must recognize identifiers, keywords, literals, operators, punctuation, comments, and newline boundaries.

### 4.1 Character handling

The initial identifier syntax uses ASCII characters.

- Identifiers begin with an ASCII letter or underscore.
- Subsequent identifier characters may include letters, digits, and underscores.
- Unicode characters are supported inside string and character literals.
- Unicode identifiers are not supported by the initial syntax definition.

### 4.2 Whitespace

Spaces, tabs, and carriage returns separate tokens.

Newlines have syntactic significance and are handled according to Section 17.

Whitespace inside strings and character literals is preserved.

### 4.3 Longest-match rule

When multiple operators or tokens could match the same source prefix, the lexer recognizes the longest valid token.

For example:

```flint
value == target
```

The lexer must recognize `==` as one equality operator.

### 4.4 Source positions

Every token should retain its source location.

The lexer should track:

- Source file identity.
- Starting byte offset.
- Ending byte offset.
- Line number.
- Column position.

This information is required for precise compiler diagnostics, error highlighting, and editor integration.

## 5. Identifiers and Reserved Keywords

### 5.1 Identifier examples

```flint
player
player_score
MAX_CONNECTIONS
userID
_internal_value
```

Identifiers are case-sensitive.

`player`, `Player`, and `PLAYER` refer to different identifiers.

### 5.2 Reserved keywords

The following keywords are reserved by the proposed core syntax.

| Keyword | Purpose |
|:--|:--|
| `as` | Explicit conversion or aliasing |
| `break` | Exit a loop |
| `const` / `constant` | Constant declaration |
| `continue` | Skip the current loop iteration |
| `else` | Alternative conditional branch |
| `end` | Terminate a code block |
| `enum` | Enumeration declaration |
| `false` | Boolean literal |
| `fn` / `function` | Function declaration |
| `for` | Iteration |
| `if` | Conditional statement |
| `in` | Iteration membership |
| `let` | Immutable binding |
| `match` | Pattern matching |
| `mod` / `module` | Module declaration |
| `pub` / `public` | Public visibility |
| `ret` / `return` | Return statement |
| `struct` | Structure declaration |
| `true` | Boolean literal |
| `type` | Type alias |
| `unsafe` | Explicit unsafe boundary |
| `use` / `import` | Import declaration |
| `var` | Mutable binding |
| `while` | Conditional loop |

Reserved keywords cannot be used as ordinary identifiers.

## 6. Comments

Flint uses a custom comment delimiter:

```flint
//# Comment text #//
```

The same opening and closing delimiters support both single-line and multiline comments.

Comments are not executable code. The lexer discards comment contents before parsing while retaining source-position information for diagnostics.

### 6.1 Single-line comments

```flint
//# This is a comment. #//

let score: i32 = 100
```

Comments may also appear after a statement:

```flint
let score: i32 = 100 //# Current player score. #//
```

### 6.2 Multiline comments

```flint
//#
    This is a multiline comment.

    It may contain explanations,
    implementation notes, or reminders.

    None of this is executable code.
#//

fn calculate(): i32
    ret 100
end fn
```

### 6.3 Comment rules

- `//#` begins a comment.
- `#//` ends a comment.
- Comments may appear between declarations and statements.
- Comments may span multiple lines.
- Nested comments are not supported in the initial syntax.
- Unterminated comments produce a compiler error.
- Comment text is not interpreted as source code.
- Comment delimiters inside string and character literals are ordinary literal contents.

Documentation comments that can be collected by the compiler for API documentation remain an open design area.

## 7. Literals

Literals represent fixed values directly in source code.

### 7.1 Integer literals

The proposed syntax supports decimal, hexadecimal, binary, and digit separators.

```flint
let decimal = 1000
let hexadecimal = 0xFF
let binary = 0b1010
let separated = 1_000_000
```

Underscores may separate digits in valid positions.

### 7.2 Floating-point literals

```flint
let decimal = 3.14159
let scientific = 1.25e-4
let negative = -12.5
```

### 7.3 Boolean literals

```flint
let enabled = true
let disabled = false
```

### 7.4 Character literals

Character literals use single quotation marks.

```flint
let letter = 'A'
let newline = '\n'
```

A character literal represents one character value. Its exact encoding and type representation are defined in `type-system.md`.

### 7.5 String literals

String literals use double quotation marks.

```flint
let greeting = "Hello, Flint!"
let message = "Performance and security."
```

Proposed escape sequences:

| Escape | Meaning |
|:--|:--|
| `\n` | Newline |
| `\r` | Carriage return |
| `\t` | Horizontal tab |
| `\\` | Backslash |
| `\"` | Double quotation mark |
| `\0` | Null character |
| `\u{...}` | Unicode code point |

String ownership, allocation, encoding, and representation are defined separately.

### 7.6 Array literals

```flint
let scores = [10, 20, 30, 40]
```

### 7.7 Tuple literals

```flint
let position = (100, 200)
```

Literal typing and storage rules are defined in the type-system and memory-model specifications.

## 8. Variables and Constants

Flint distinguishes immutable bindings, mutable bindings, and constants.

### 8.1 Immutable bindings

The `let` keyword declares an immutable binding.

```flint
let player_name: String = "Zyphor"
let score: i32 = 500
```

An immutable binding cannot be reassigned after initialization.

### 8.2 Mutable bindings

The `var` keyword declares a mutable binding.

```flint
var score: i32 = 100

score = score + 50
score += 10
```

Mutability applies to the binding. It does not automatically determine whether referenced or contained data can be modified.

### 8.3 Type inference

Type annotations may be omitted when the compiler can determine the type unambiguously.

```flint
let username = "Player"
let attempts = 5
var health = 100
```

Ambiguous expressions must be rejected or require sufficient type information.

### 8.4 Constants

The `const` and `constant` keywords declare constants.

```flint
const MAX_PLAYERS: u32 = 64
constant APPLICATION_NAME: String = "Flint"
```

Both spellings have identical semantics.

Constants are intended to have values established during compilation. Permitted expressions and compile-time evaluation rules belong in the type-system and compiler specifications.

## 9. Types and Annotations

Flint uses colon-based type annotations.

The general form is:

```flint
let variable: Type = value
```

### 9.1 Primitive type names

The proposed built-in type vocabulary includes:

| Type | Intended category |
|:--|:--|
| `bool` | Boolean |
| `i8` | Signed 8-bit integer |
| `i16` | Signed 16-bit integer |
| `i32` | Signed 32-bit integer |
| `i64` | Signed 64-bit integer |
| `i128` | Signed 128-bit integer |
| `u8` | Unsigned 8-bit integer |
| `u16` | Unsigned 16-bit integer |
| `u32` | Unsigned 32-bit integer |
| `u64` | Unsigned 64-bit integer |
| `u128` | Unsigned 128-bit integer |
| `f32` | 32-bit floating point |
| `f64` | 64-bit floating point |
| `char` | Character |
| `String` | String value |

Exact representation and behavior are defined in `type-system.md`.

### 9.2 Generic types

Generic type parameters use angle brackets.

```flint
let values: Array<i32>
let names: Array<String>
```

Generic declarations and inference rules are defined separately.

### 9.3 Fixed-size arrays

The proposed fixed-size array notation is:

```flint
let values: [i32; 4]
```

The length represents the number of elements. The semicolon inside this type form separates the element type from the size; it does not terminate a statement.

### 9.4 Tuple types

Tuple types use parentheses.

```flint
let position: (i32, i32)
```

### 9.5 Function types

Function types use the `fn` keyword.

```flint
let operation: fn(i32, i32): i32
```

The exact function type representation is defined in `type-system.md`.

Reference, pointer, ownership, and lifetime annotations must be finalized alongside the memory model.

## 10. Functions

Functions may be declared with either `fn` or `function`.

### 10.1 Basic function declaration

```flint
fn greet()
    std.io.println("Hello, Flint!")
end fn
```

The full-name form is also valid:

```flint
function greet()
    std.io.println("Hello, Flint!")
end function
```

### 10.2 Parameters

Parameters use identifier and type annotation pairs.

```flint
fn greet(name: String)
    std.io.println(name)
end fn
```

Multiple parameters are separated by commas.

```flint
fn calculate(a: i32, b: i32): i32
    ret a + b
end fn
```

### 10.3 Return types

Return types are declared after the parameter list using a colon.

```flint
fn multiply(a: i32, b: i32): i32
    ret a * b
end fn
```

The `->` return-type operator is not part of the proposed core syntax.

When no return type is specified, the function has the unit return type.

### 10.4 Return statements

Functions may return using either `ret` or `return`.

```flint
fn calculate_score(base: i32, bonus: i32): i32
    ret base + bonus
end fn
```

The full-name form:

```flint
function calculate_score(base: i32, bonus: i32): i32
    return base + bonus
end function
```

A function returning the unit type may use an explicit return:

```flint
fn log_message()
    std.io.println("Operation completed")
    ret
end fn
```

### 10.5 Function block endings

Both `end fn` and `end function` terminate a function block.

The closing form does not have to match the spelling used to open the function.

These are both valid:

```flint
fn first_example()
    perform_operation()
end fn

fn second_example()
    perform_operation()
end function
```

The parser treats both closing forms as the same function terminator.

### 10.6 Generic functions

Generic parameters use angle brackets.

```flint
fn identity<T>(value: T): T
    ret value
end fn
```

Generic constraints and resolution rules belong in `type-system.md`.

## 11. Structures and Enumerations

### 11.1 Structures

Structures use the `struct` keyword and terminate with `end struct`.

```flint
pub struct Player
    pub name: String
    health: u32
    level: u32
end struct
```

Fields use identifier and type annotation pairs.

### 11.2 Structure initialization

The proposed constructor-style syntax uses named fields.

```flint
let player = Player(
    name: "Zyphor",
    health: 100,
    level: 1
)
```

The compiler must distinguish named structure initialization from ordinary function calls through parsing and semantic resolution.

### 11.3 Field access

The dot operator accesses fields.

```flint
let health = player.health
```

### 11.4 Enumerations

Enumerations use the `enum` keyword and terminate with `end enum`.

```flint
enum Direction
    North
    South
    East
    West
end enum
```

### 11.5 Enumeration values with data

Variants may contain associated values.

```flint
enum Result<T, E>
    Success(T)
    Failure(E)
end enum
```

The memory layout, representation, and matching semantics belong in `type-system.md`.

### 11.6 Type aliases

The `type` keyword creates a type alias.

```flint
type UserId = u64
type Score = i32
```

## 12. Modules and Imports

Modules organize source code into logical namespaces.

### 12.1 Module declarations

Both `mod` and `module` are valid.

```flint
mod game.player
```

Equivalent full-name form:

```flint
module game.player
```

### 12.2 Import declarations

Both `use` and `import` introduce dependencies.

```flint
use std.io
use std.math.sqrt
```

Equivalent full-name form:

```flint
import std.io
import std.math.sqrt
```

### 12.3 Import aliases

The `as` keyword creates an import alias.

```flint
use std.io as io
```

### 12.4 Qualified names

The dot operator separates components of a qualified name.

```flint
std.io.println("Hello")
```

The parser represents qualified names consistently. Semantic analysis determines whether a component refers to a module, type, member, or value.

## 13. Visibility

Flint uses `pub` or `public` to mark declarations that are externally accessible.

Declarations without an explicit visibility modifier are private by default.

### 13.1 Public declarations

```flint
pub fn calculate(): i32
    ret 100
end fn
```

The full-name form:

```flint
public function calculate(): i32
    return 100
end function
```

### 13.2 Private declarations

```flint
fn internal_calculation(): i32
    ret 50
end fn
```

### 13.3 Public structure fields

```flint
pub struct User
    pub id: u64
    name: String
end struct
```

Visibility boundaries between modules, packages, and external dependencies belong in the module and dependency specifications.

## 14. Expressions and Operators

Expressions represent values or operations that produce values.

### 14.1 Arithmetic operators

| Operator | Operation |
|:--|:--|
| `+` | Addition |
| `-` | Subtraction |
| `*` | Multiplication |
| `/` | Division |
| `%` | Remainder |

```flint
let total = price * quantity
let remaining = total % 10
```

### 14.2 Comparison operators

| Operator | Operation |
|:--|:--|
| `==` | Equal |
| `!=` | Not equal |
| `<` | Less than |
| `>` | Greater than |
| `<=` | Less than or equal |
| `>=` | Greater than or equal |

### 14.3 Logical operators

| Operator | Operation |
|:--|:--|
| `&&` | Logical AND |
| `||` | Logical OR |
| `!` | Logical NOT |

Logical AND and OR use short-circuit evaluation.

```flint
if health > 0 && alive == true
    std.io.println("Player is alive")
end if
```

### 14.4 Bitwise operators

| Operator | Operation |
|:--|:--|
| `&` | Bitwise AND |
| `|` | Bitwise OR |
| `^` | Bitwise XOR |
| `~` | Bitwise NOT |
| `<<` | Left shift |
| `>>` | Right shift |

### 14.5 Assignment operators

| Operator | Operation |
|:--|:--|
| `=` | Assignment |
| `+=` | Addition assignment |
| `-=` | Subtraction assignment |
| `*=` | Multiplication assignment |
| `/=` | Division assignment |
| `%=` | Remainder assignment |
| `&=` | Bitwise AND assignment |
| `|=` | Bitwise OR assignment |
| `^=` | Bitwise XOR assignment |

Assignment is a statement, not a general value-producing expression in the initial syntax.

### 14.6 Function calls

```flint
let result = calculate(10, 20)
```

### 14.7 Field access

```flint
let username = player.name
```

### 14.8 Array indexing

```flint
let first = values[0]
```

### 14.9 Explicit type conversion

The `as` keyword is proposed for explicit conversions.

```flint
let identifier = value as u64
```

Conversion rules and permitted conversions are defined in `type-system.md`.

### 14.10 Operator precedence

Operators are evaluated according to the following precedence, from highest to lowest.

| Precedence | Operators | Associativity |
|:--:|:--|:--|
| 1 | Function call `()`, indexing `[]`, member access `.` | Left |
| 2 | Type conversion `as` | Left |
| 3 | Unary `!`, `-`, `+`, `~` | Right |
| 4 | `*`, `/`, `%` | Left |
| 5 | `+`, `-` | Left |
| 6 | `<<`, `>>` | Left |
| 7 | `&` | Left |
| 8 | `^` | Left |
| 9 | `|` | Left |
| 10 | `<`, `>`, `<=`, `>=` | Non-associative |
| 11 | `==`, `!=` | Non-associative |
| 12 | `&&` | Left |
| 13 | `||` | Left |
| 14 | Assignment operators | Right |

Parentheses explicitly group expressions.

```flint
let result = (a + b) * c
```

## 15. Control Flow

All control-flow blocks use explicit termination keywords.

### 15.1 Conditional statements

Conditional statements use `if`, `else if`, and `else`, and terminate with `end if`.

```flint
if health > 50
    std.io.println("Healthy")
else if health > 0
    std.io.println("Injured")
else
    std.io.println("Defeated")
end if
```

Parentheses around conditions are not required.

### 15.2 While loops

The `while` keyword repeats a block while its condition evaluates to true.

```flint
var counter: i32 = 0

while counter < 10
    counter += 1
end while
```

### 15.3 For loops

The `for` keyword iterates over a collection or supported iterable value.

```flint
for player in players
    process_player(player)
end for
```

Iteration and ownership rules are defined separately.

### 15.4 Break

The `break` keyword terminates the nearest enclosing loop.

```flint
while true
    if health <= 0
        break
    end if
end while
```

### 15.5 Continue

The `continue` keyword skips the remainder of the current loop iteration.

```flint
for player in players
    if player.health <= 0
        continue
    end if

    process_player(player)
end for
```

### 15.6 Pattern matching

The `match` keyword introduces pattern matching and terminates with `end match`.

```flint
match direction
    Direction.North => move_north()
    Direction.South => move_south()
    Direction.East => move_east()
    Direction.West => move_west()
end match
```

The initial syntax proposes variant and literal patterns, along with the wildcard `_`.

Pattern binding, destructuring, exhaustiveness checking, and expression-valued matching require further type-system definition.

## 16. Unsafe Operations

Unsafe operations must be identifiable in source code.

The proposed syntax uses explicit unsafe blocks.

```flint
unsafe
    perform_unsafe_operation()
end unsafe
```

Unsafe function declarations may use:

```flint
unsafe fn low_level_operation()
    perform_unsafe_operation()
end fn
```

The exact rules governing unsafe operations, caller obligations, memory access, and safety verification belong in `memory-model.md` and `security-model.md`.

Unsafe syntax does not imply that arbitrary memory access or unchecked behavior is automatically permitted.

## 17. Newlines and Block Termination

Newlines are syntactically significant in Flint.

They terminate simple statements and separate declarations.

### 17.1 Statement termination

Simple statements end at a newline.

```flint
let score: i32 = 100
var health: i32 = 75

health -= 10

std.io.println(health)
```

Semicolons are not required and are not part of the proposed core statement syntax.

### 17.2 Block termination

Blocks use explicit `end` markers.

| Opening construct | Closing marker |
|:--|:--|
| `fn` or `function` | `end fn` or `end function` |
| `if` | `end if` |
| `while` | `end while` |
| `for` | `end for` |
| `match` | `end match` |
| `struct` | `end struct` |
| `enum` | `end enum` |
| `unsafe` | `end unsafe` |

Both function closing forms are equivalent, regardless of the spelling used in the opening declaration.

Other block endings must use the corresponding block name.

### 17.3 Nested blocks

Nested blocks are closed explicitly and in reverse order of their opening.

```flint
fn example()
    if condition
        while another_condition
            perform_operation()
        end while
    end if
end fn
```

A mismatched or missing block terminator must produce a compiler diagnostic identifying the relevant source location.

### 17.4 Multiline expressions

Newlines inside balanced parentheses and square brackets are treated as continuation whitespace.

```flint
fn calculate(
    first: i32,
    second: i32
): i32
    ret first + second
end fn
```

Trailing operators and separators may also continue an expression onto the following line.

```flint
let result = first +
    second +
    third
```

The lexer must preserve physical source positions even when a newline is treated as continuation whitespace.

### 17.5 No automatic semicolon insertion

Flint does not insert semicolons based on line breaks.

The parser uses newline tokens as statement boundaries according to the grammar and continuation rules defined here.

### 17.6 Formatting conventions

Recommended formatting:

- Four spaces for indentation.
- One declaration or simple statement per line.
- Consistent spaces around binary operators.
- One block terminator per line.
- Multiline parameter lists for long signatures.
- Trailing commas where supported in multiline lists.
- No unnecessary whitespace around parentheses or brackets.

A dedicated formatter should eventually enforce a canonical formatting style.

## 18. Complete Syntax Example

The following example combines the proposed core syntax.

```flint
mod application
use std.io

const MAX_PLAYERS: u32 = 64

pub struct Player
    pub name: String
    health: u32
    level: u32
end struct

enum PlayerState
    Active
    Inactive
    Eliminated
end enum

//# Calculates the player's health. #//
fn calc_health(base: u32, bonus: u32): u32
    ret base + bonus
end fn

fn display_player(player: Player)
    io.println(player.name)
    io.println(player.health)
end fn

pub fn main(): i32
    let player = Player(
        name: "Zyphor",
        health: 100,
        level: 1
    )

    var players_online: u32 = 1

    if players_online < MAX_PLAYERS
        players_online += 1
    end if

    while players_online > 0
        players_online -= 1
    end while

    display_player(player)

    ret 0
end fn
```

This is an illustrative syntax example, not a claim that the current compiler can compile it. Standard-library APIs, type compatibility, ownership rules, and other semantics still need implementation.

## 19. Initial Grammar

The following EBNF describes the proposed initial grammar.

It is intended to guide lexer and parser implementation. It does not replace semantic analysis or type checking.

### 19.1 Grammar notation

| Notation | Meaning |
|:--|:--|
| `::=` | Is defined as |
| `|` | Alternative |
| `{ ... }` | Zero or more repetitions |
| `[ ... ]` | Optional |
| `"..."` | Literal token |
| `NEWLINE` | Significant newline token |
| `EOF` | End of source file |

Keyword aliases are normalized by the lexer before parsing.

### 19.2 Program structure

```ebnf
program              ::= {NEWLINE}
                         [module_declaration NEWLINE {NEWLINE}]
                         {import_declaration NEWLINE {NEWLINE}}
                         {top_level_declaration NEWLINE {NEWLINE}}
                         EOF ;

module_declaration   ::= MODULE path ;

import_declaration   ::= IMPORT path
                         [AS identifier] ;

top_level_declaration
                     ::= [visibility] declaration ;

visibility           ::= PUBLIC ;

declaration          ::= function_declaration
                       | struct_declaration
                       | enum_declaration
                       | type_alias_declaration
                       | constant_declaration ;
```

### 19.3 Declarations

```ebnf
function_declaration ::= [UNSAFE]
                         FN identifier
                         [generic_parameters]
                         "(" [parameter_list] ")"
                         [return_type]
                         NEWLINE
                         block_body
                         END FN ;

parameter_list       ::= parameter
                         {"," parameter}
                         [","] ;

parameter            ::= identifier ":" type ;

return_type          ::= ":" type ;

generic_parameters   ::= "<" identifier
                         {"," identifier}
                         [","] ">" ;

struct_declaration   ::= STRUCT identifier
                         [generic_parameters]
                         NEWLINE
                         {field_declaration NEWLINE}
                         END STRUCT ;

field_declaration    ::= [visibility]
                         identifier ":" type ;

enum_declaration     ::= ENUM identifier
                         [generic_parameters]
                         NEWLINE
                         {enum_variant NEWLINE}
                         END ENUM ;

enum_variant         ::= identifier
                         ["(" type_list ")"] ;

type_alias_declaration
                     ::= TYPE identifier
                         [generic_parameters]
                         "=" type ;

constant_declaration ::= CONST identifier
                         [":" type]
                         "=" expression ;
```

### 19.4 Statements and blocks

```ebnf
block_body           ::= {NEWLINE}
                         {statement NEWLINE {NEWLINE}} ;

statement            ::= variable_declaration
                       | assignment_statement
                       | return_statement
                       | break_statement
                       | continue_statement
                       | expression_statement
                       | if_statement
                       | while_statement
                       | for_statement
                       | match_statement
                       | unsafe_block ;

variable_declaration
                     ::= ("let" | "var")
                         identifier
                         [":" type]
                         "=" expression ;

assignment_statement ::= assignable
                         assignment_operator
                         expression ;

assignment_operator  ::= "=" | "+=" | "-=" | "*="
                       | "/=" | "%=" | "&="
                       | "|=" | "^=" ;

return_statement     ::= RETURN [expression] ;

break_statement      ::= "break" ;

continue_statement   ::= "continue" ;

expression_statement ::= expression ;

if_statement         ::= "if" expression NEWLINE
                         block_body
                         {"else" "if" expression NEWLINE block_body}
                         ["else" NEWLINE block_body]
                         END "if" ;

while_statement      ::= "while" expression NEWLINE
                         block_body
                         END "while" ;

for_statement        ::= "for" identifier "in" expression NEWLINE
                         block_body
                         END "for" ;

unsafe_block         ::= "unsafe" NEWLINE
                         block_body
                         END "unsafe" ;
```

### 19.5 Pattern matching

```ebnf
match_statement      ::= "match" expression NEWLINE
                         {NEWLINE}
                         {match_arm NEWLINE {NEWLINE}}
                         END "match" ;

match_arm            ::= pattern "=>" expression ;

pattern              ::= "_"
                       | literal
                       | path
                       | path "(" [pattern_list] ")" ;

pattern_list         ::= pattern {"," pattern} [","] ;
```

The initial grammar treats each match arm as one expression. More complex arm bodies require an explicit future syntax decision.

### 19.6 Expressions

```ebnf
expression           ::= logical_or ;

logical_or           ::= logical_and
                         {"||" logical_and} ;

logical_and          ::= bitwise_or
                         {"&&" bitwise_or} ;

bitwise_or           ::= bitwise_xor
                         {"|" bitwise_xor} ;

bitwise_xor          ::= bitwise_and
                         {"^" bitwise_and} ;

bitwise_and          ::= equality
                         {"&" equality} ;

equality             ::= comparison
                         {("==" | "!=") comparison} ;

comparison           ::= shift_expression
                         {("<" | ">" | "<=" | ">=")
                         shift_expression} ;

shift_expression     ::= additive
                         {("<<" | ">>") additive} ;

additive             ::= multiplicative
                         {("+" | "-") multiplicative} ;

multiplicative       ::= cast_expression
                         {("*" | "/" | "%") cast_expression} ;

cast_expression      ::= unary_expression
                         {"as" type} ;

unary_expression     ::= ("!" | "-" | "+" | "~")
                         unary_expression
                       | postfix_expression ;

postfix_expression   ::= primary_expression
                         {call_suffix
                         | index_suffix
                         | member_suffix} ;

call_suffix          ::= "(" [argument_list] ")" ;

index_suffix         ::= "[" expression "]" ;

member_suffix        ::= "." identifier ;

argument_list        ::= argument
                         {"," argument}
                         [","] ;

argument             ::= [identifier ":"]
                         expression ;

primary_expression   ::= literal
                       | identifier
                       | "(" expression ")"
                       | tuple_literal
                       | array_literal ;
```

A structure initializer uses the same parenthesized named-argument form as a call:

```flint
Player(name: "Zyphor", health: 100)
```

The parser may initially represent this as a call expression. Semantic analysis determines whether the target is a function or a structure constructor.

### 19.7 Types

```ebnf
type                 ::= function_type
                       | array_type
                       | tuple_type
                       | generic_type
                       | path ;

function_type        ::= FN "(" [type_list] ")"
                         ":" type ;

array_type           ::= "[" type ";" expression "]" ;

tuple_type           ::= "(" type_list ")" ;

generic_type         ::= path "<" type_list ">" ;

type_list            ::= type {"," type} [","] ;
```

### 19.8 Structures and paths

```ebnf
tuple_literal        ::= "(" expression
                         "," expression
                         {"," expression}
                         [","] ")" ;

array_literal        ::= "["
                         [expression
                         {"," expression}
                         [","]]
                         "]" ;

assignable           ::= path
                       | identifier {index_suffix} ;

path                 ::= identifier
                         {"." identifier} ;

identifier           ::= identifier_start
                         {identifier_continue} ;

identifier_start     ::= letter | "_" ;

identifier_continue ::= letter | digit | "_" ;
```

Qualified paths and field access share the dot separator. The parser retains their syntactic structure, and semantic analysis resolves whether each component refers to a module, type, field, member, or value.

### 19.9 Literals

```ebnf
literal              ::= integer_literal
                       | floating_literal
                       | string_literal
                       | character_literal
                       | boolean_literal ;

boolean_literal      ::= "true" | "false" ;
```

Detailed numerical tokenization, escape sequences, and malformed literal detection are handled by the lexical specification.

### 19.10 Newline handling

The grammar uses `NEWLINE` to identify statement boundaries.

The lexer must apply these rules:

1. Preserve newlines as tokens when they separate statements.
2. Treat newlines inside balanced parentheses and square brackets as continuation whitespace.
3. Treat a newline following a continuation operator or separator as continuation whitespace.
4. Preserve source positions even when a newline is not emitted as a statement boundary.
5. Never infer a missing block terminator.
6. Report unexpected end-of-file when a required block terminator is missing.

The exact continuation-token set must be implemented and tested consistently with the grammar.

## 20. Reserved and Future Syntax

The following features require additional design before inclusion in the stable core grammar.

| Feature | Current direction |
|:--|:--|
| Ownership and borrowing syntax | Defined alongside the memory model |
| Pointer and reference types | Defined alongside the memory model |
| Traits and interfaces | Requires type-system design |
| Closures and anonymous functions | Future design |
| Async and await | Future concurrency design |
| Pattern destructuring | Future pattern-matching extension |
| Variadic functions | Open |
| Macros and compile-time metaprogramming | Future design |
| Operator overloading | Open |
| Error-handling syntax | Requires error-model design |
| Raw string literals | Open |
| Unicode identifiers | Open |
| Documentation comment syntax | Open |
| Formatter keyword preference | Planned tooling feature |

These features should not be introduced into the lexer and parser until their syntax and interaction with existing rules have been established.

## 21. Syntax Decisions

The following table records the current syntax direction.

| Subject | Rule | Status |
|:--|:--|:--|
| Source extension | `.flint` | Accepted |
| Function keyword | `fn` / `function` | Accepted |
| Module keyword | `mod` / `module` | Accepted |
| Import keyword | `use` / `import` | Accepted |
| Return keyword | `ret` / `return` | Accepted |
| Constant keyword | `const` / `constant` | Accepted |
| Public keyword | `pub` / `public` | Accepted |
| Immutable binding | `let` | Proposed |
| Mutable binding | `var` | Proposed |
| Type annotation | `name: Type` | Proposed |
| Function return type | `fn main(): i32` | Proposed |
| Code blocks | Explicit `end` markers | Proposed |
| Statement termination | Newline-based | Proposed |
| Automatic semicolon insertion | Not supported | Proposed |
| Ordinary comments | `//# ... #//` | Accepted direction |
| Module path separator | `.` | Proposed |
| Field access | `.` | Proposed |
| Unsafe boundary | `unsafe ... end unsafe` | Proposed |
| Identifier character set | ASCII initially | Proposed |
| Operator precedence | Defined in this document | Proposed |
| Generic parameters | Angle brackets | Proposed |

**Implementation rule:** The lexer and parser must follow the accepted syntax specification. Syntax changes must be documented and reviewed before implementation. Keyword aliases must normalize to shared internal tokens.

---

<div align="center">

  **Flint**

  *Built with precision. Designed for performance and security.*

</div>
