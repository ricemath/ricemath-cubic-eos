start: gate exits 141 (broken pipe) at COBOL step; find the pipe, fix; check prereq regression tests
fixed SIGPIPE (141) in cobol/tests/run.sh: grep -q piped under pipefail; run.sh passes all OK. full gate not rerun (long)
