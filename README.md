# Loops 100 

# 1AHIT SEW Workpackage 4 - Loops

The tasks for this work package are divided into individual tasks. Each task is located in its own directory. All submitted files must be in the specified directories.

## Automatic Tests

The submitted examples are tested automatically. The existing tests are only for illustrative purposes - they do not represent a complete verification of the functionality.

---

## Program 00

The program asks the user for an integer. It then outputs all integers from 0 up to and including the entered number in ascending order, each separated by a line break. The output ends with a line break.

### Example Output

```
Please enter a final number: 3

0
1
2
3
```

## Program 01

The program asks the user for an integer. It then outputs all integers from 0 up to and including the entered number in ascending order. A space is output before each number. The output ends with a line break.

### Example Output

```
Please enter a final number: 3

 0 1 2 3
```

## Program 02

The program asks the user for an integer. It then outputs all integers from 0 up to and including the entered number in ascending order. The numbers are separated by a comma and a space (", "). After the last number, no separator should occur, but instead a line break should be output.

If the entered number is less than zero, the error message `Only positive numbers!` should be output.

### Example Output

```
Please enter a final number: 3

0, 1, 2, 3
```

```
Please enter a final number: -1

Only positive numbers!
```

## Program 03

The program asks the user for an integer. It then outputs all integers from 0 up to and including the entered number in ascending order. The numbers are separated by a comma and a space (", "). After the last number, no separator should occur, but instead a line break should be output.

If the entered number is less than zero, it should count downwards.

### Example Output

```
Please enter a final number: 3

0, 1, 2, 3
```

```
Please enter a final number: -2

0, -1, -2
```

## Program 04

The program asks the user for an integer. It then outputs the sum of all integers from 0 up to the entered number.

### Example Output

```
Please enter a final number: 3

The sum of all numbers from 0 to 3 is 6.
```

```
Please enter a final number: -2

The sum of all numbers from 0 to -2 is -3.
```

## Program 05

The program asks the user for an integer. It then outputs whether the entered number is a prime number.

### Example Output

```
Please enter a number: 3

3 is prime.
```

or

```
Please enter a number: 4

4 is not prime.
```

### Notes

A number is a prime number if it is divisible only by itself or by 1 without a remainder. This means: If you find a number that is greater than 1 and smaller than the entered number and can divide the given number without a remainder, then it is not a prime number.

## Program 06

The program asks the user for an integer. It then outputs the digit sum of the number.

### Example Output

```
Please enter a number: 312

The digit sum is 6.
```

### Notes

* The digit sum is the sum of the digit values of a natural number.
    In this example, `3 + 1 + 2`

## Program 07

The program reads two floating-point numbers from the console as long as both inputs are 0.0 and calculates the arithmetic mean of these numbers.

### Example Output

```
Please enter the first number:  3.0
Please enter the second number: 6.0
---------
Mean: 4.5
----------------------------------------
Please enter the first number:  2.0
Please enter the second number: 6.0
---------
Mean: 3.0
----------------------------------------
Please enter the first number:  0.0
Please enter the second number: 0.0
---------
Mean: 0.0
----------------------------------------
```

## Program 08

The program outputs a table of all characters in the ASCII table.

### Example Output

```
001
002
003
...
032  
033 !
034 "
...
125 }
```

### Notes

* The first three digits are the numeric value of the character.
* A space follows.
* For the numeric values 32 (' ') to 126 ('~'), the output of the character follows.
* For the numeric values 0 to 31, as well as 127, no output occurs as these are non-printable characters.

## Program 09

The program asks the user to enter a number between 100 and 200.

If the user enters a value outside this range, they are friendly notified of their error.

### Example Output

```
Please enter a number bigger or equal to 100 and smaller or equal to 200: 99
Told you inbetween 100 and 200, you fool!
Please enter a number bigger or equal to 100 and smaller or equal to 200: 100
Great, thanks! Your input was 100.
```

## Program 10

The program asks the user to enter a number between 100 and 200.

If the user enters a value outside this range, they are friendly notified of their error.

If the user enters something other than a number, they are also notified of their error.

### Example Output

```
Please enter a number bigger or equal to 100 and smaller or equal to 200: 99
Told you inbetween 100 and 200, you fool!
Please enter a number bigger or equal to 100 and smaller or equal to 200: Onehundret
A-NUMBER, Not an text!
Please enter a number bigger or equal to 100 and smaller or equal to 200: 100
Great, thanks! Your input was 100.
```
