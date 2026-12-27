@echo off
echo Standing in every sort of place on this world and measuring what each costs.
echo This takes some minutes. Leave the machine alone until the result opens.
start /wait "" terracognita.exe --areas-benchmark
start "" areas-benchmark.txt
