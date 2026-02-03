10 PRINT "Array Demo - Multiplication Table"
20 DIM A(10)
30 LET I = 0
40 IF I >= 10 THEN 80
50 LET A(I) = I * 5
60 LET I = I + 1
70 GOTO 40
80 PRINT "Values in array:"
90 LET J = 0
100 IF J >= 10 THEN 140
110 PRINT "A(", J, ") = ", A(J)
120 LET J = J + 1
130 GOTO 100
140 END
