/* Scalar C library dispatch; generated adapters contain no EOS formulas. */
#include "mex.h"
#include "ricemath_cubiceos.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static void invalid(const char *why)
{
    mexErrMsgIdAndTxt("ricemath:cubiceos:invalid_input", "%s", why);
}
static double number(const mxArray *in, mwIndex i)
{
    if (mxIsSingle(in)) { return (double)((const float *)mxGetData(in))[i]; }
    return ((const double *)mxGetData(in))[i];
}
static void put(mxArray *out, mwIndex i, double value)
{
    if (mxIsSingle(out)) { ((float *)mxGetData(out))[i] = (float)value; }
    else { ((double *)mxGetData(out))[i] = value; }
}
static int32_t enum_code(double value)
{
    if (!isfinite(value) || value < 0 || value > 3 || floor(value) != value) {
        invalid("family or phase must be an integer code from 0 through 3");
        return -1;
    }
    return (int32_t)value;
}
static void checked(int32_t status, const rm_cubiceos_error_detail *detail)
{
    if (status != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:cubiceos:%s",
                       rm_cubiceos_error_kind_name(status));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}
typedef mxArray *(*Adapter)(const mxArray *const *, mwIndex, mxClassID);
typedef struct { const char *name; int count; Adapter wide; Adapter narrow; } Entry;
#include "ricemath_cubiceos_mex_table.h"

static mxArray *functions(void)
{
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    mxArray *out = mxCreateCellMatrix(1, count + 2);
    for (size_t i = 0; i < count; ++i) { mxSetCell(out, i, mxCreateString(entries[i].name)); }
    mxSetCell(out, count, mxCreateString("version"));
    mxSetCell(out, count + 1, mxCreateString("functions"));
    return out;
}
static mxArray *evaluate(const Entry *entry, int nrhs, const mxArray *const *in)
{
    if (nrhs != entry->count) { invalid("wrong argument count"); return NULL; }
    const mxClassID cls = mxGetClassID(in[0]);
    const mwSize count = mxGetNumberOfElements(in[0]);
    for (int j = 0; j < nrhs; ++j) {
        if ((!mxIsDouble(in[j]) && !mxIsSingle(in[j])) || mxIsComplex(in[j]) ||
            mxIsSparse(in[j]) || mxGetClassID(in[j]) != cls ||
            mxGetNumberOfElements(in[j]) != count ||
            mxGetNumberOfDimensions(in[j]) != mxGetNumberOfDimensions(in[0])) {
            invalid("expected full real arrays of equal precision and shape"); return NULL;
        }
        for (mwSize d = 0; d < mxGetNumberOfDimensions(in[0]); ++d) {
            if (mxGetDimensions(in[j])[d] != mxGetDimensions(in[0])[d]) {
                invalid("expected equal shapes"); return NULL;
            }
        }
    }
    mxArray *out = mxCreateCellArray(mxGetNumberOfDimensions(in[0]), mxGetDimensions(in[0]));
    const Adapter adapter = cls == mxSINGLE_CLASS ? entry->narrow : entry->wide;
    for (mwIndex i = 0; i < count; ++i) { mxSetCell(out, i, adapter(in, i, cls)); }
    return out;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[96];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        invalid("expected a function name and at most one output"); return;
    }
    mxArray *out = NULL;
    if (nrhs == 1 && strcmp(name, "version") == 0) { out = mxCreateString(rm_cubiceos_version()); }
    else if (nrhs == 1 && strcmp(name, "functions") == 0) { out = functions(); }
    else {
        for (size_t j = 0; j < sizeof(entries) / sizeof(entries[0]); ++j) {
            if (strcmp(name, entries[j].name) == 0) {
                out = evaluate(&entries[j], nrhs - 1, prhs + 1); break;
            }
        }
    }
    if (out == NULL) { invalid("unknown function or wrong argument count"); return; }
    if (nlhs == 0) { mxDestroyArray(out); }
    else { plhs[0] = out; }
}
