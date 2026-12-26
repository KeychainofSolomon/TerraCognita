@echo off
echo Measuring what lava costs on this machine. This takes some minutes.
start /wait "" terracognita.exe --lava-benchmark
start "" lava-benchmark.txt
