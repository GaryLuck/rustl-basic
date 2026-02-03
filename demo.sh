#!/bin/bash

# BASIC Interpreter Demo Script
# This script demonstrates how to use the BASIC interpreter

echo "=========================================="
echo "BASIC Interpreter Demonstration"
echo "=========================================="
echo ""

echo "To compile the interpreter, run:"
echo "  rustc -O basic_interpreter.rs -o basic"
echo ""

echo "Then you can run it:"
echo "  ./basic"
echo ""

echo "=========================================="
echo "Sample Session:"
echo "=========================================="
echo ""

cat << 'EOF'
$ ./basic
BASIC Interpreter
Commands: LIST, RUN, NEW, LOAD <file>, SAVE <file>, QUIT
Statements: PRINT, LET, GOTO, IF...THEN, DIM, END

> 10 PRINT "Counting from 1 to 5"
> 20 LET I = 1
> 30 IF I > 5 THEN 70
> 40 PRINT I
> 50 LET I = I + 1
> 60 GOTO 30
> 70 PRINT "Done!"
> 80 END
> LIST
10 PRINT "Counting from 1 to 5"
20 LET I = 1
30 IF I > 5 THEN 70
40 PRINT I
50 LET I = I + 1
60 GOTO 30
70 PRINT "Done!"
80 END
> RUN
Counting from 1 to 5
1
2
3
4
5
Done!
> SAVE count.bas
Program saved
> QUIT
Goodbye!

========================================
Loading and running a saved program:
========================================

$ ./basic
> LOAD fibonacci.bas
Program loaded
> LIST
10 PRINT "Fibonacci Sequence Calculator"
20 PRINT "Enter how many numbers to generate:"
30 LET N = 10
40 LET A = 0
50 LET B = 1
60 LET I = 0
70 PRINT "Fibonacci sequence:"
80 IF I >= N THEN 140
90 PRINT A
100 LET C = A + B
110 LET A = B
120 LET B = C
130 LET I = I + 1
140 GOTO 80
150 PRINT "Done!"
160 END
> RUN
Fibonacci Sequence Calculator
Enter how many numbers to generate:
Fibonacci sequence:
0
1
1
2
3
5
8
13
21
34
Done!

========================================
Array demonstration:
========================================

> NEW
Program cleared
> LOAD array_demo.bas
Program loaded
> RUN
Array Demo - Multiplication Table
Values in array:
A( 0 ) =  0
A( 1 ) =  5
A( 2 ) =  10
A( 3 ) =  15
A( 4 ) =  20
A( 5 ) =  25
A( 6 ) =  30
A( 7 ) =  35
A( 8 ) =  40
A( 9 ) =  45

EOF

echo "=========================================="
echo "Available Sample Programs:"
echo "=========================================="
echo ""
echo "1. fibonacci.bas - Generates Fibonacci sequence"
echo "2. array_demo.bas - Demonstrates array usage"
echo ""

echo "You can create your own programs using:"
echo ""
echo "Commands:"
echo "  LIST       - Show the current program"
echo "  RUN        - Execute the program"
echo "  NEW        - Clear the program"
echo "  LOAD <file> - Load a program from file"
echo "  SAVE <file> - Save program to file"
echo "  QUIT       - Exit the interpreter"
echo ""
echo "Statements (with line numbers):"
echo "  PRINT      - Print values or strings"
echo "  LET        - Assign to variables or arrays"
echo "  GOTO       - Jump to line number"
echo "  IF...THEN  - Conditional jump"
echo "  DIM        - Declare array"
echo "  END        - End program"
echo ""
