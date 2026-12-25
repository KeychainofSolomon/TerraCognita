@echo off
echo Measuring what lava costs on this machine. This takes a minute or two.
start /wait "" terracognita.exe --lava-test
start "" lava-test.txt
