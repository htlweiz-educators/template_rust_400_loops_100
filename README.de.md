# Loops 100

# 1AHIT SEW Workpackage 4 - Schleifen

Die Aufgabenstellungen dieses Workpackage sind in einzelne Aufgaben unterteilt. Jede Aufgabe befindet sich in einem eigenen Verzeichnis. Alle abgegebenen Dateien müssen sich in den vorgegeben Verzeichnissen befinden.


## Automatic Tests

Die abgegebenen Beispiele werden automatisiert getestet. Die vorhandenen Tests sind hierbei lediglich beispielhaft - sie stellen keine vollständige Überprüfung der Funktionalität dar.

---

## Program 00

Das Programm fragt den Benutzer nach einer Ganzzahl. Im Anschluss gibt es alle Ganzzahlen von 0 bis einschließlich der eingegebenen Zahl in aufsteigender Reihenfolge jeweils getrennt durch einen Zeilenumbruch aus. Die Ausgabe wird mit einem Zeilenumbruch abgeschlossen.

### Beispieloutput

```
Please enter a final number:  3

0
1
2
3
```

## Program 01

Das Programm fragt den Benutzer nach einer Ganzzahl. Im Anschluss gibt es alle Ganzzahlen von 0 bis einschließlich der eingegebenen Zahl in aufsteigender Reihenfolge aus. Vor jeder Zahl wird ein Leerzeichen ausgegeben. Die Ausgabe wird mit einem Zeilenumbruch abgeschlossen.

### Beispieloutput

```
Please enter a final number:  3

 0 1 2 3
```

## Program 02

Das Programm fragt den Benutzer nach einer Ganzzahl. Im Anschluss gibt es alle Ganzzahlen von 0 bis einschließlich der eingegebenen Zahl in aufsteigender Reihenfolge aus. Die Zahlen werden durch ein Komma und ein Leerzeichen (", ") getrennt. Nach der letzten Zahl soll keine Trennung mehr stattfinden, sondern stattdessen ein Zeilenumbruch ausgegeben werden.

Falls die eingegebene Zahl kleiner als Null ist, soll die Fehlermeldung `Only positive numbers!` ausgegeben werden.

### Beispieloutput

```
Please enter a final number:  3

0, 1, 2, 3
```

```
Please enter a final number:  -1

Only positive numbers!
```

## Program 03

Das Programm fragt den Benutzer nach einer Ganzzahl. Im Anschluss gibt es alle Ganzzahlen von 0 bis einschließlich der eingegebenen Zahl in aufsteigender Reihenfolge aus. Die Zahlen werden durch ein Komma und ein Leerzeichen (", ") getrennt. Nach der letzten Zahl soll keine Trennung mehr stattfinden, sondern stattdessen ein Zeilenumbruch ausgegeben werden.

Falls die eingegebene Zahl kleiner als Null ist, soll abwärts gezählt werden.

### Beispieloutput

```
Please enter a final number:  3

0, 1, 2, 3
```

```
Please enter a final number:  -2

0, -1, -2
```

## Program 04

Das Programm fragt den Benutzer nach einer Ganzzahl. Im Anschluss gibt es die Summe aller Ganzzahlen von 0 bis zur eingegebenen Zahl aus.

### Beispieloutput

```
Please enter a final number:  3

The sum of all numbers from 0 to 3 is 6.
```

```
Please enter a final number:  -2

The sum of all numbers from 0 to -2 is -3.
```

## Program 05

Das Programm fragt den Benutzer nach einer Ganzzahl. Im Anschluss gibt es aus, ob die eingegebene Zahl eine Primzahl ist.

### Beispieloutput

```
Please enter a number:  3

3 is prime.
```

oder

```
Please enter a number:  4

4 is not prime.
```


### Hinweise

Eine Zahl ist dann eine Primzahl, wenn sie nur durch sich selbst oder durch 1 ohne Rest teilbar ist. Das heißt: Wenn Sie eine Zahl finden, die größer als 1 und kleiner als die eingegebene Zahl ist und die gegebene Zahl ohne Rest teilen kann, dann ist sie keine Primzahl.

## Program 06

Das Programm fragt den Benutzer nach einer Ganzzahl. Im Anschluss gibt es aus die Quersumme der Zahl aus.

### Beispieloutput

```
Please enter a number:  312

The digit sum is 6.
```

### Hinweise

* Die Quersumme ist die Summe der Ziffernwerte einer natürlichen Zahl. 
    In diesem Beispiel also `3 + 1 + 2`

## Program 07

Das Programm liest so lange zwei Gleitkommazahlen von der Konsole ein und berechnet den arithmetischen Mittelwert dieser Zahlen, bis beide Eingaben 0.0 sind.

### Beispieloutput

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

Das Programm gibt eine Tabelle aller Zeichen der ASCII-Tabelle aus.

### Beispieloutput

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


### Hinweise

* Die ersten drei Ziffern sind der Zahlenwert des Zeichens.
* Danach folgt ein Leerzeichen.
* Danach folgt für die Zahlenwerte 32 (' ') bis 126 ('~') die Ausgabe des Zeichens.
* Für die Zahlenwerte 0 bis 31, sowie 127 erfolgt keine Ausgabe, da es sich um nicht druckbare Zeichen handelt.

## Program 09

Das Programm fordert den Benutzer auf eine Zahl zwischen 100 und 200 einzugeben.

Gibt der Benutzer einen Wert ausserhalb dieses Intervalls aus, wird er freundlich auf seinen Fehler hingewiesen.

### Beispieloutput

```
Please enter a number bigger or equal to 100 and smaller or equal to 200: 99
Told you inbetween 100 and 200, you fool!
Please enter a number bigger or equal to 100 and smaller or equal to 200: 100
Great, thanks! Your input was 100.
```

## Program 10

Das Programm fordert den Benutzer auf eine Zahl zwischen 100 und 200 einzugeben.

Gibt der Benutzer einen Wert ausserhalb dieses Intervalls aus, wird er freundlich auf seinen Fehler hingewiesen.

Gibt der Benutzer etwas anderes als eine Zahl ein wird er auch auf seinen Fehler hingewiesen.

### Beispieloutput

```
Please enter a number bigger or equal to 100 and smaller or equal to 200: 99
Told you inbetween 100 and 200, you fool!
Please enter a number bigger or equal to 100 and smaller or equal to 200: Onehundret
A-NUMBER, Not an text!
Please enter a number bigger or equal to 100 and smaller or equal to 200: 100
Great, thanks! Your input was 100.
```
