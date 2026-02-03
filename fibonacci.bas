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
