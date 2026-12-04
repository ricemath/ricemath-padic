/* MATLAB/Octave gateway. Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_padic.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct entry {
    const char *name;
    int count;
    int vector;
    mxArray *(*call)(const mxArray **args, mwIndex index, rm_padic_error_detail *fault);
} entry;

static void invalid(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:padic:invalid_input", "%s", reason);
    abort();
}
static mwIndex offset(const mxArray *arg, mwIndex index) {
    return mxGetNumberOfElements(arg) == 1 ? 0 : index;
}
static void require_scalar(const mxArray *arg) {
    if (mxGetNumberOfElements(arg) != 1) { invalid("Expected a scalar parameter"); }
}
static size_t slice_length(const mxArray *arg) {
    const size_t count = mxGetNumberOfElements(arg);
    if (mxGetNumberOfDimensions(arg) != 2 ||
        (mxGetM(arg) > 1 && mxGetN(arg) > 1) || count > 64) {
        invalid("Expected a row or column slice of at most 64 entries");
    }
    return count;
}
static double read_number(const mxArray *arg, mwIndex index, const char *type) {
    if (!mxIsDouble(arg) || mxIsComplex(arg) || mxIsSparse(arg)) {
        invalid("Expected a real full double array");
    }
    const double value = mxGetPr(arg)[offset(arg, index)];
    double lower = -9007199254740991.0;
    double upper = 9007199254740991.0;
    if (strcmp(type, "uint64_t") == 0) { lower = 0; }
    if (strcmp(type, "uint32_t") == 0) { lower = 0; upper = 4294967295.0; }
    if (strcmp(type, "int32_t") == 0) { lower = -2147483648.0; upper = 2147483647.0; }
    if (!isfinite(value) || trunc(value) != value || value < lower || value > upper) {
        invalid("Integer outside the exact input range");
    }
    return value;
}
static uint64_t read_uint64_t(const mxArray *arg, mwIndex index) {
    if (mxIsUint64(arg) && !mxIsComplex(arg)) {
        return ((const uint64_t *)mxGetData(arg))[offset(arg, index)];
    }
    return (uint64_t)read_number(arg, index, "uint64_t");
}
static int64_t read_int64_t(const mxArray *arg, mwIndex index) {
    if (mxIsInt64(arg) && !mxIsComplex(arg)) {
        return ((const int64_t *)mxGetData(arg))[offset(arg, index)];
    }
    return (int64_t)read_number(arg, index, "int64_t");
}
static const mxArray *field(const mxArray *arg, mwIndex index, const char *name) {
    const mxArray *value = mxGetField(arg, offset(arg, index), name);
    if (value == NULL || mxGetNumberOfElements(value) != 1) { invalid("Missing scalar C field"); }
    return value;
}
static uint64_t read_unsigned(const mxArray *arg) {
    if (mxIsUint64(arg) && !mxIsComplex(arg)) { return *(const uint64_t *)mxGetData(arg); }
    return (uint64_t)read_number(arg, 0, "uint64_t");
}
static rm_padic_value read_value(const mxArray *arg, mwIndex index) {
    if (!mxIsStruct(arg)) { invalid("Expected a p-adic struct"); }
    rm_padic_value value = {0};
    value.p = read_unsigned(field(arg, index, "p"));
    value.unit = read_unsigned(field(arg, index, "unit"));
    value.val = (int32_t)read_number(field(arg, index, "val"), 0, "int32_t");
    value.prec = (uint32_t)read_number(field(arg, index, "prec"), 0, "uint32_t");
    return value;
}
static rm_padic_int128 read_wide(const mxArray *arg, mwIndex index) {
    if (mxIsStruct(arg)) {
        const rm_padic_int128 value = {read_unsigned(field(arg, index, "lo")),
                                      read_unsigned(field(arg, index, "hi"))};
        return value;
    }
    return rm_padic_int128_from_i64((int64_t)read_number(arg, index, "int64_t"));
}
static mxArray *pack_uint64_t(uint64_t value) {
    mxArray *result = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    *(uint64_t *)mxGetData(result) = value;
    return result;
}
static mxArray *pack_int32_t(int32_t value) { return mxCreateDoubleScalar((double)value); }
static mxArray *pack_uint32_t(uint32_t value) { return mxCreateDoubleScalar((double)value); }
static mxArray *pack_rm_padic_value(rm_padic_value value) {
    const char *names[] = {"p", "unit", "val", "prec"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, names);
    mxSetField(result, 0, "p", pack_uint64_t(value.p));
    mxSetField(result, 0, "unit", pack_uint64_t(value.unit));
    mxSetField(result, 0, "val", pack_int32_t(value.val));
    mxSetField(result, 0, "prec", pack_uint32_t(value.prec));
    return result;
}
static mxArray *pack_rm_padic_int128(rm_padic_int128 value) {
    const char *names[] = {"lo", "hi"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, names);
    mxSetField(result, 0, "lo", pack_uint64_t(value.lo));
    mxSetField(result, 0, "hi", pack_uint64_t(value.hi));
    return result;
}
static mxArray *pack_pair(mxArray *numerator, mxArray *denominator) {
    const char *names[] = {"out_num", "out_den"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, names);
    mxSetField(result, 0, "out_num", numerator);
    mxSetField(result, 0, "out_den", denominator);
    return result;
}
static mxArray *pack_rm_padic_vertex(rm_padic_vertex value) {
    const char *names[] = {"degree", "valuation"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, names);
    mxSetField(result, 0, "degree", pack_uint32_t(value.degree));
    mxSetField(result, 0, "valuation", pack_uint32_t(value.valuation));
    return result;
}
static mxArray *pack_rm_padic_root_valuation(rm_padic_root_valuation value) {
    const char *names[] = {"numerator", "denominator", "multiplicity"};
    mxArray *result = mxCreateStructMatrix(1, 1, 3, names);
    mxArray *numerator = mxCreateNumericMatrix(1, 1, mxINT64_CLASS, mxREAL);
    *(int64_t *)mxGetData(numerator) = value.numerator;
    mxSetField(result, 0, "numerator", numerator);
    mxSetField(result, 0, "denominator", pack_uint64_t(value.denominator));
    mxSetField(result, 0, "multiplicity", pack_uint32_t(value.multiplicity));
    return result;
}
static mxArray *column(mxArray *sample, size_t count) {
    mxArray *result = NULL;
    if (mxIsStruct(sample)) {
        const int fields = mxGetNumberOfFields(sample);
        const char *names[4] = {NULL};
        for (int index = 0; index < fields; ++index) {
            names[index] = mxGetFieldNameByNumber(sample, index);
        }
        result = mxCreateStructMatrix((mwSize)count, 1, fields, names);
    } else { result = mxCreateNumericMatrix((mwSize)count, 1, mxGetClassID(sample), mxREAL); }
    mxDestroyArray(sample);
    return result;
}
static void set_column(mxArray *result, mwIndex index, mxArray *value) {
    if (mxIsStruct(result)) {
        for (int field_index = 0; field_index < mxGetNumberOfFields(value); ++field_index) {
            mxSetFieldByNumber(result, index, field_index,
                              mxDuplicateArray(mxGetFieldByNumber(value, 0, field_index)));
        }
    } else {
        const size_t width = mxGetElementSize(value);
        memcpy((unsigned char *)mxGetData(result) + (size_t)index * width, mxGetData(value), width);
    }
    mxDestroyArray(value);
}
static int check_status(int32_t code, const rm_padic_error_detail *detail,
                        rm_padic_error_detail *fault) {
    *fault = *detail;
    return code != 0;
}
static mxArray *pack_error(const rm_padic_error_detail *detail) {
    const char *names[] = {"status", "kind_name", "field", "reason"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, names);
    mxSetField(result, 0, "status", pack_int32_t(detail->code));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_padic_error_kind_name(detail->code)));
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t values[] = {detail->expected, detail->found, detail->index};
    const double scalars[] = {detail->expected_value, detail->found_value};
    for (unsigned int index = 0; index < 5; ++index) {
        if ((detail->set & (1U << index)) != 0) {
            const int slot = mxAddField(result, numbers[index]);
            mxSetFieldByNumber(result, 0, slot, index < 3 ? pack_uint64_t(values[index]) :
                               mxCreateDoubleScalar(scalars[index - 3]));
        }
    }
    return result;
}
#include "ricemath_padic_mex_table.h"

static mxArray *invoke(const char *name, int nrhs, const mxArray *prhs[],
                       rm_padic_error_detail *fault) {
    const entry *selected = NULL;
    for (size_t index = 0; index < sizeof(entries) / sizeof(entries[0]); ++index) {
        if (strcmp(name, entries[index].name) == 0) { selected = &entries[index]; break; }
    }
    if (selected == NULL || selected->count != nrhs - 1) { invalid("Unknown name or arity"); }
    if (selected->vector != 0) { return selected->call(prhs + 1, 0, fault); }
    mwSize length = 1;
    for (int arg = 1; arg < nrhs; ++arg) {
        if (mxGetNumberOfElements(prhs[arg]) != 1) { length = (mwSize)mxGetNumberOfElements(prhs[arg]); }
    }
    for (int arg = 1; arg < nrhs; ++arg) {
        const mwSize size = (mwSize)mxGetNumberOfElements(prhs[arg]);
        if (size != 1 && size != length) { invalid("Input shapes must agree"); }
    }
    mxArray *result = mxCreateCellMatrix(1, length);
    for (mwIndex index = 0; index < length; ++index) {
        mxSetCell(result, index, selected->call(prhs + 1, index, fault));
        if (fault->code != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[80];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected a function name"); }
    rm_padic_error_detail fault = {0};
    mxArray *result = NULL;
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        const size_t count = sizeof(entries) / sizeof(entries[0]);
        result = mxCreateCellMatrix(1, (mwSize)count);
        for (size_t index = 0; index < count; ++index) {
            mxSetCell(result, (mwIndex)index, mxCreateString(entries[index].name));
        }
    } else if (strcmp(name, "version") == 0 && nrhs == 1) {
        result = mxCreateString(rm_padic_version());
    } else { result = invoke(name, nrhs, prhs, &fault); }
    if (nlhs == 2) { plhs[1] = fault.code == 0 ? mxCreateDoubleMatrix(0, 0, mxREAL) : pack_error(&fault); }
    if (nlhs >= 1) { plhs[0] = result; } else { mxDestroyArray(result); }
}
