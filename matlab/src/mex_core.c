#include "mex.h"
#include "ricemath_cubic_eos_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static void invalid(const char *why) {
    mexErrMsgIdAndTxt("ricemath:cubiceos:invalid_input", "%s", why);
}
static double number(const mxArray *in, mwIndex i) {
    if (mxIsSingle(in)) { return (double)((const float *)mxGetData(in))[i]; }
    return ((const double *)mxGetData(in))[i];
}
static void put(const mxArray *out, mwIndex i, double value) {
    if (mxIsSingle(out)) { ((float *)mxGetData(out))[i] = (float)value; }
    else { ((double *)mxGetData(out))[i] = value; }
}
static int32_t enum_code(double value) {
    if (!isfinite(value) || value < 0 || value > 3 || floor(value) != value) {
        invalid("family or phase must be an integer code from 0 through 3"); return -1; }
    return (int32_t)value;
}
static mxArray *error_detail(const rm_cubiceos_error_detail *d) {
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    mxArray *out = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(out, 0, "status", mxCreateDoubleScalar(d->code));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_cubiceos_error_kind_name(d->code)));
    mxSetField(out, 0, "field", mxCreateString(d->field));
    mxSetField(out, 0, "reason", mxCreateString(d->reason));
    const char *optional[] = {"expected", "found", "index", "expected_value", "found_value"};
    const double values[] = {(double)d->expected, (double)d->found, (double)d->index,
                             d->expected_value, d->found_value};
    for (unsigned j = 0; j < 5; ++j) {
        if ((d->set & (1U << j)) != 0) {
            (void)mxAddField(out, optional[j]);
            mxSetField(out, 0, optional[j], mxCreateDoubleScalar(values[j]));
        }
    }
    return out;
}
static double scalar(const mxArray *in) {
    if (mxGetNumberOfElements(in) != 1) { invalid("expected a scalar state input"); }
    return number(in, 0);
}
static void *vector(const mxArray *in, void *empty) {
    if (mxGetNumberOfDimensions(in) != 2 ||
        (mxGetNumberOfElements(in) != 0 && mxGetM(in) != 1 && mxGetN(in) != 1)) {
        invalid("expected a real vector");
    }
    return mxGetNumberOfElements(in) == 0 ? empty : mxGetData(in);
}
static size_t components(const mxArray *const *in, rm_cubiceos_component *out) {
    const size_t n = mxGetNumberOfElements(in[0]);
    if (n > RM_CUBICEOS_MAX_COMPONENTS || mxGetNumberOfElements(in[1]) != n ||
        mxGetNumberOfElements(in[2]) != n) { invalid("component field lengths differ or exceed 64"); }
    double empty = 0;
    for (size_t j = 0; j < 3; ++j) { (void)vector(in[j], &empty); }
    for (size_t j = 0; j < n; ++j) {
        out[j].tc = number(in[0], (mwIndex)j);
        out[j].pc = number(in[1], (mwIndex)j);
        out[j].omega = number(in[2], (mwIndex)j);
    }
    return n;
}
static size_t components_f32(const mxArray *const *in, rm_cubiceos_component_f32 *out) {
    const size_t n = mxGetNumberOfElements(in[0]);
    if (n > RM_CUBICEOS_MAX_COMPONENTS || mxGetNumberOfElements(in[1]) != n ||
        mxGetNumberOfElements(in[2]) != n) { invalid("component field lengths differ or exceed 64"); }
    float empty = 0;
    for (size_t j = 0; j < 3; ++j) { (void)vector(in[j], &empty); }
    for (size_t j = 0; j < n; ++j) {
        out[j].tc = (float)number(in[0], (mwIndex)j);
        out[j].pc = (float)number(in[1], (mwIndex)j);
        out[j].omega = (float)number(in[2], (mwIndex)j);
    }
    return n;
}
typedef mxArray *(*Adapter)(const mxArray *const *, mwIndex, mxClassID, rm_cubiceos_error_detail *);
typedef struct { const char *name; Adapter wide; Adapter narrow; int count; int sliced; } Entry;
typedef mxArray *(*UAdapter)(const mxArray *const *, rm_cubiceos_error_detail *);
typedef struct { const char *name; UAdapter wide; UAdapter narrow; int count; } UEntry;
/* Pack the measured outputs: value, std_dev, a width x inputs gradient, notes and reasons. */
static mxArray *uresult(mxClassID cls, size_t width, size_t inputs, const char *const *names,
                        const double *value, const double *std_dev, const double *grad,
                        const int32_t *note) {
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable", "note", "inputs"};
    mxArray *out = mxCreateStructMatrix(1, 1, 6, fields);
    mxArray *val = mxCreateNumericMatrix(1, (mwSize)width, cls, mxREAL);
    mxArray *dev = mxCreateNumericMatrix(1, (mwSize)width, cls, mxREAL);
    mxArray *gra = mxCreateNumericMatrix((mwSize)width, (mwSize)inputs, cls, mxREAL);
    mxArray *why = mxCreateCellMatrix(1, (mwSize)width);
    mxArray *kinds = mxCreateDoubleMatrix(1, (mwSize)width, mxREAL);
    mxArray *list = mxCreateCellMatrix(1, (mwSize)inputs);
    for (size_t i = 0; i < width; ++i) {
        put(val, (mwIndex)i, value[i]);
        put(dev, (mwIndex)i, std_dev[i]);
        for (size_t j = 0; j < inputs; ++j) { put(gra, (mwIndex)(i + j * width), grad[i * inputs + j]); }
        mxSetCell(why, (mwIndex)i, mxCreateString((note[i] & 255) == RM_CUBICEOS_NOTE_UNAVAILABLE
                                                      ? rm_cubiceos_note_text(note[i]) : ""));
        mxGetPr(kinds)[i] = (double)note[i];
    }
    for (size_t j = 0; j < inputs; ++j) { mxSetCell(list, (mwIndex)j, mxCreateString(names[j])); }
    mxSetField(out, 0, "value", val);
    mxSetField(out, 0, "std_dev", dev);
    mxSetField(out, 0, "gradient", gra);
    mxSetField(out, 0, "unavailable", why);
    mxSetField(out, 0, "note", kinds);
    mxSetField(out, 0, "inputs", list);
    return out;
}
static size_t count_input(double value) {
    if (!isfinite(value) || value < 1 || value > 100000 || floor(value) != value) {
        invalid("npoints must be a whole number from 1 through 100000"); }
    return (size_t)value;
}
static int32_t branch_code(double value) {
    if (value != 0 && value != 1) { invalid("branch must be 0 (bubble) or 1 (dew)"); }
    return (int32_t)value;
}
static double as_double(size_t value) { return (double)value; }
static double value_at(mxClassID cls, const void *data, size_t j) {
    const unsigned char *bytes = (const unsigned char *)data;
    if (cls == mxSINGLE_CLASS) {
        float f = 0;
        memcpy(&f, bytes + j * sizeof f, sizeof f);
        return (double)f;
    }
    double d = 0;
    memcpy(&d, bytes + j * sizeof d, sizeof d);
    return d;
}
static mxArray *scalar_result(mxClassID cls, double value) {
    mxArray *out = mxCreateNumericMatrix(1, 1, cls, mxREAL);
    put(out, 0, value);
    return out;
}
static mxArray *column_result(mxClassID cls, size_t rows, const void *data) {
    mxArray *out = mxCreateNumericMatrix((mwSize)rows, 1, cls, mxREAL);
    for (size_t j = 0; j < rows; ++j) { put(out, (mwIndex)j, value_at(cls, data, j)); }
    return out;
}
/* Copy row-major data with the given row stride into a rows x cols MATLAB matrix. */
static mxArray *matrix_result(mxClassID cls, size_t rows, size_t cols, const void *data,
                              size_t stride) {
    mxArray *out = mxCreateNumericMatrix((mwSize)rows, (mwSize)cols, cls, mxREAL);
    for (size_t r = 0; r < rows; ++r) {
        for (size_t c = 0; c < cols; ++c) {
            put(out, (mwIndex)(r + c * rows), value_at(cls, data, r * stride + c));
        }
    }
    return out;
}
#include "ricemath_cubiceos_mex_table.h"
static mxArray *evaluate_uncertain(const UEntry *entry, int nrhs, const mxArray *const *in,
                                   rm_cubiceos_error_detail *detail) {
    if (nrhs != 2) { invalid("expected values and std_dev"); return NULL; }
    const mxClassID cls = mxGetClassID(in[0]);
    for (int j = 0; j < 2; ++j) {
        if ((!mxIsDouble(in[j]) && !mxIsSingle(in[j])) || mxIsComplex(in[j]) ||
            mxIsSparse(in[j]) || mxGetClassID(in[j]) != cls ||
            mxGetNumberOfElements(in[j]) != (size_t)entry->count) {
            invalid("expected one value and one std_dev for each argument"); return NULL;
        }
    }
    return (cls == mxSINGLE_CLASS ? entry->narrow : entry->wide)(in, detail);
}
static mxArray *functions(void) {
    const mwSize count = (mwSize)(sizeof(entries) / sizeof(entries[0]));
    mxArray *out = mxCreateCellMatrix(1, count + 2);
    for (mwIndex i = 0; i < count; ++i) { mxSetCell(out, i, mxCreateString(entries[i].name)); }
    mxSetCell(out, count, mxCreateString("version"));
    mxSetCell(out, count + 1, mxCreateString("functions"));
    return out;
}
static void vector_inputs(int nrhs, const mxArray *const *in, mxClassID cls) {
    for (int j = 0; j < nrhs; ++j) {
        if ((!mxIsDouble(in[j]) && !mxIsSingle(in[j])) || mxIsComplex(in[j]) ||
            mxIsSparse(in[j]) || mxGetClassID(in[j]) != cls) {
            invalid("expected full real inputs of equal precision");
        }
    }
}
static mxArray *evaluate(const Entry *entry, int nrhs, const mxArray *const *in,
                         rm_cubiceos_error_detail *detail) {
    if (nrhs != entry->count) { invalid("wrong argument count"); return NULL; }
    const mxClassID cls = mxGetClassID(in[0]);
    if (entry->sliced) {
        vector_inputs(nrhs, in, cls);
        const Adapter adapter = cls == mxSINGLE_CLASS ? entry->narrow : entry->wide;
        return adapter(in, 0, cls, detail);
    }
    const size_t count = mxGetNumberOfElements(in[0]);
    for (int j = 0; j < nrhs; ++j) {
        if ((!mxIsDouble(in[j]) && !mxIsSingle(in[j])) || mxIsComplex(in[j]) ||
            mxIsSparse(in[j]) || mxGetClassID(in[j]) != cls ||
            mxGetNumberOfElements(in[j]) != count ||
            mxGetNumberOfDimensions(in[j]) != mxGetNumberOfDimensions(in[0])) {
            invalid("expected full real arrays of equal precision and shape"); return NULL;
        }
        for (mwSize d = 0; d < mxGetNumberOfDimensions(in[0]); ++d) {
            if (mxGetDimensions(in[j])[d] != mxGetDimensions(in[0])[d]) {
                invalid("expected equal shapes"); return NULL; }
        }
    }
    mxArray *out = mxCreateCellArray(mxGetNumberOfDimensions(in[0]), mxGetDimensions(in[0]));
    const Adapter adapter = cls == mxSINGLE_CLASS ? entry->narrow : entry->wide;
    for (size_t i = 0; i < count; ++i) {
        mxSetCell(out, (mwIndex)i, adapter(in, (mwIndex)i, cls, detail));
        if (detail->code != 0) { break; }
    }
    return out;
}
static mxArray *dispatch(const char *name, int nrhs, const mxArray *const *in,
                         rm_cubiceos_error_detail *detail) {
    if (nrhs == 1 && strcmp(name, "version") == 0) { return mxCreateString(rm_cubiceos_version()); }
    if (nrhs == 1 && strcmp(name, "functions") == 0) { return functions(); }
    if (strncmp(name, "u:", 2) == 0) {
        for (size_t j = 0; j < sizeof(uentries) / sizeof(uentries[0]); ++j) {
            if (strcmp(name + 2, uentries[j].name) == 0) {
                return evaluate_uncertain(&uentries[j], nrhs - 1, in + 1, detail);
            }
        }
        return NULL;
    }
    for (size_t j = 0; j < sizeof(entries) / sizeof(entries[0]); ++j) {
        if (strcmp(name, entries[j].name) == 0) {
            return evaluate(&entries[j], nrhs - 1, in + 1, detail);
        }
    }
    return NULL;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        invalid("expected a function name and at most two outputs"); return;
    }
    rm_cubiceos_error_detail detail = {0};
    mxArray *out = dispatch(name, nrhs, prhs, &detail);
    if (out == NULL) { invalid("unknown function or wrong argument count"); return; }
    if (detail.code != 0) {
        mxDestroyArray(out);
        out = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    if (nlhs == 2) {
        plhs[1] = detail.code == 0 ? mxCreateDoubleMatrix(0, 0, mxREAL) : error_detail(&detail);
    }
    if (nlhs == 0) { mxDestroyArray(out); }
    else { plhs[0] = out; }
}
