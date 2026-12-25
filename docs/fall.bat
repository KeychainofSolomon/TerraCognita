@echo off
set /p number=Number of the rock to bring down (1 to 498, see almanac.txt): 
start /wait "" terracognita.exe --fall %number%
start "" fall-%number%.txt
