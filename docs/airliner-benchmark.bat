@echo off
echo Measuring what each part of the view from an airliner costs.
echo This takes some minutes. Leave the machine alone until the result opens.
start /wait "" terracognita.exe --areas-benchmark --only Airliner
start "" areas-benchmark.txt
