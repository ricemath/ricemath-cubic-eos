# Language coverage

Each language folder of this library should have the same functions as the C header. A function
can be missing in a language for a reason that you can read in the table below. A function that
is missing and has no reason is listed in `tools/language_gaps/LANGUAGE.txt`; it is not written yet. The
check `tools/check_language_functions.py` compares the names and runs in the gate.

| language | function | reason |
| --- | --- | --- |
| excel | mixture_check | The wasm backend has no standalone mixture-validation export; its calculation calls validate mixture inputs and report cell errors. |
| excel | phase_envelope_size | The wasm backend owns the envelope buffers and returns arrays; native caller buffer lengths are not exposed to worksheet functions. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
