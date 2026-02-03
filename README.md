# BASIC Interpreter

A fully functional BASIC interpreter written in Rust that supports arithmetic expressions, variables, arrays, and control flow statements.

## Features

- **Integer arithmetic**: Addition, subtraction, multiplication, division, modulo
- **Variables**: Single letters A-Z (automatically initialized to 0)
- **Arrays**: One-dimensional arrays with DIM statement
- **Control flow**: GOTO, IF...THEN statements
- **I/O**: PRINT statement with strings and expressions
- **File operations**: LOAD and SAVE programs
- **Interactive mode**: LIST, RUN, NEW commands

## Building

### Option 1: Using rustc directly
```bash
rustc basic_interpreter.rs -o basic
```

Or with optimizations:

```bash
rustc -O basic_interpreter.rs -o basic
```

### Option 2: Using Cargo (recommended)
```bash
cargo build --release
```

The compiled binary will be at `target/release/basic`

You can also run directly with:
```bash
cargo run --release
```

## Running

```bash
./basic
```

## Commands

### Interactive Commands

- `LIST` - Display the current program
- `RUN` - Execute the current program
- `NEW` - Clear the current program
- `LOAD <filename>` - Load a program from a file
- `SAVE <filename>` - Save the current program to a file
- `QUIT` or `EXIT` - Exit the interpreter

### BASIC Statements

All statements must be prefixed with a line number (positive integer).

#### PRINT
Print values and strings to the console.

```basic
10 PRINT "Hello, World!"
20 PRINT A, B, C
30 PRINT "Result:", A + B
```

#### LET
Assign values to variables or array elements.

```basic
10 LET A = 42
20 LET B = A * 2 + 10
30 LET C = (A + B) / 2
40 LET D(5) = 100
```

#### DIM
Declare an array with a specified size.

```basic
10 DIM A(10)
20 DIM B(100)
```

Arrays are 0-indexed.

#### GOTO
Jump to a specific line number.

```basic
10 LET A = 0
20 LET A = A + 1
30 PRINT A
40 GOTO 20
```

#### IF...THEN
Conditional jump to a line number.

```basic
10 LET A = 5
20 IF A > 10 THEN 50
30 PRINT "A is not greater than 10"
40 GOTO 60
50 PRINT "A is greater than 10"
60 END
```

Supported comparison operators:
- `=` (equal)
- `<>` (not equal)
- `<` (less than)
- `>` (greater than)
- `<=` (less than or equal)
- `>=` (greater than or equal)

#### END
Terminate program execution.

```basic
100 END
```

## Expression Syntax

### Arithmetic Operators
- `+` Addition
- `-` Subtraction
- `*` Multiplication
- `/` Integer division
- `%` Modulo

### Operator Precedence
1. Parentheses `()`
2. Multiplication, Division, Modulo `*`, `/`, `%`
3. Addition, Subtraction `+`, `-`

### Examples
```basic
10 LET A = 2 + 3 * 4        # A = 14
20 LET B = (2 + 3) * 4      # B = 20
30 LET C = 10 % 3           # C = 1
40 LET D = A(5) + B(3) * 2  # Array access
```

## Sample Programs

### Example 1: Fibonacci Sequence
```basic
10 PRINT "Fibonacci Sequence"
20 LET N = 10
30 LET A = 0
40 LET B = 1
50 LET I = 0
60 IF I >= N THEN 120
70 PRINT A
80 LET C = A + B
90 LET A = B
100 LET B = C
110 LET I = I + 1
120 GOTO 60
130 END
```

### Example 2: Array Usage
```basic
10 PRINT "Array Demo"
20 DIM A(10)
30 LET I = 0
40 IF I >= 10 THEN 80
50 LET A(I) = I * I
60 LET I = I + 1
70 GOTO 40
80 LET J = 0
90 IF J >= 10 THEN 130
100 PRINT "A(", J, ") = ", A(J)
110 LET J = J + 1
120 GOTO 90
130 END
```

### Example 3: Finding Maximum
```basic
10 PRINT "Find maximum of 5 numbers"
20 DIM N(5)
30 LET N(0) = 15
40 LET N(1) = 42
50 LET N(2) = 8
60 LET N(3) = 67
70 LET N(4) = 23
80 LET M = N(0)
90 LET I = 1
100 IF I >= 5 THEN 140
110 IF N(I) <= M THEN 130
120 LET M = N(I)
130 LET I = I + 1
140 GOTO 100
150 PRINT "Maximum value:", M
160 END
```

## Usage Example

```
$ ./basic
BASIC Interpreter
Commands: LIST, RUN, NEW, LOAD <file>, SAVE <file>, QUIT
Statements: PRINT, LET, GOTO, IF...THEN, DIM, END

> 10 PRINT "Hello, World!"
> 20 END
> LIST
10 PRINT "Hello, World!"
20 END
> RUN
Hello, World!
> SAVE hello.bas
Program saved
> NEW
Program cleared
> LOAD hello.bas
Program loaded
> RUN
Hello, World!
> QUIT
Goodbye!
```

## Implementation Details

- **Variables**: 26 variables (A-Z), initialized to 0
- **Arrays**: Dynamic arrays with user-defined sizes
- **Line numbers**: Positive integers, executed in ascending order
- **Arithmetic**: Integer-only arithmetic operations
- **Error handling**: Comprehensive error messages for common mistakes

## Limitations

- Only integer arithmetic (no floating-point)
- Variables limited to single uppercase letters (A-Z)
- Arrays are one-dimensional
- No string variables (strings only in PRINT statements)
- No INPUT statement for user input during program execution
- No subroutines (GOSUB/RETURN)

## License

This is a demonstration project for educational purposes.
