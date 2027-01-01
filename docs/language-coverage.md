# Language coverage

Each language folder of this library should have the same functions as the C header. A function
can be missing in a language for a reason that you can read in the table below. A function that
is missing and has no reason is listed in `tools/language_gaps/LANGUAGE.txt`; it is not written yet. The
check `tools/check_language_functions.py` compares the names and runs in the gate.

| language | function | reason |
| --- | --- | --- |
<<<<<<< HEAD
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
=======
| ada | mixture_check | the name is Mixing.New_Mixture, which runs the check and returns the error |
| ada | phase_envelope_size | an Ada array knows its length: Point_Array and Incipient are sized from the point count, and Envelope.Work_Size gives the work size; no flat buffer length is needed |
>>>>>>> 803779a8b4dbd81a9c7f9fa2364692c6f051400c
| excel | mixture_check | The wasm backend has no standalone mixture-validation export; its calculation calls validate mixture inputs and report cell errors. |
| excel | phase_envelope_size | The wasm backend owns the envelope buffers and returns arrays; native caller buffer lengths are not exposed to worksheet functions. |
| go | phase_envelope_size | Go uses typed point slices and EnvelopeWorkSize for scratch; it has no C flat-buffer layout to size. |
| go | pure_a_derivs | the name is PureADerivations |
| go | pure_a_derivs_propagate | the name is PureADerivationsPropagate |
| go | pure_a_derivs_u | the name is PureADerivationsU |
| java | phase_envelope_size | The methods allocate their own point and composition buffers, as documented in java/README.md. |
| matlab | phase_envelope_size | The MEX gateway allocates point and composition buffers and returns MATLAB arrays; callers supply no C buffers. |
| perl | phase_envelope_size | The envelope wrappers allocate point and composition buffers and return Perl records; callers supply no C buffers. |
| r | phase_envelope_size | R allocates its envelope buffers internally, as documented by r/tests/testthat/test-functions.R. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
