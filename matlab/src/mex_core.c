/* Stateless MATLAB/Octave gateway. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_sky.h"
struct binding {
    const char *name;
    int inputs;
    int fields;
    const char *names[7];
    int32_t (*call)(const double *, double *, rm_sky_error_detail *, void *);
    int callback;
};
struct guard {
    mxArray *handle;
};
/* Call the guarded user handle; it catches every error, so none unwinds through the library. */
static int32_t body_adapter(void *ctx, double jd_tt, rm_sky_body_state *out)
{
    const struct guard *guard = ctx;
    mxArray *input[2] = {guard->handle, mxCreateDoubleScalar(jd_tt)};
    mxArray *result[3] = {NULL, NULL, NULL};
    double values[3] = {0};
    int32_t status = mexCallMATLAB(3, result, 2, input, "feval") == 0 ? 0 : 1;
    for (int i = 0; i < 3; ++i) {
        if (status == 0 &&
            (!mxIsDouble(result[i]) || mxIsComplex(result[i]) || mxIsSparse(result[i]) ||
             mxGetNumberOfElements(result[i]) != 1 || isnan(mxGetScalar(result[i])))) {
            status = 1;
        }
        if (status == 0) {
            values[i] = mxGetScalar(result[i]);
        }
        if (result[i] != NULL) {
            mxDestroyArray(result[i]);
        }
    }
    mxDestroyArray(input[1]);
    if (status == 0) {
        out->right_ascension = values[0];
        out->declination = values[1];
        out->standard_altitude = values[2];
    }
    return status;
}
static int integer_input(double value, double low, double high, const char *field,
                         int argument, rm_sky_error_detail *detail)
{
    if (isfinite(value) && value >= low && value <= high && floor(value) == value) {
        return 1;
    }
    detail->code = RM_SKY_INVALID_INPUT + 256 * (argument + 1);
    (void)snprintf(detail->field, sizeof(detail->field), "%s", field);
    (void)snprintf(detail->reason, sizeof(detail->reason), "expected an integer in range");
    return 0;
}
#include "ricemath_sky_mex_table.h"
static mxArray *evaluate(const struct binding *binding, const mxArray *inputs[])
{
    const mxArray *shape = inputs[0];
    const size_t count = mxGetNumberOfElements(shape);
    const char *names[7] = {NULL};
    for (int f = 0; f < binding->fields; ++f) { names[f] = binding->names[f]; }
    mxArray *out = binding->fields == 0
        ? mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                               mxDOUBLE_CLASS, mxREAL)
        : mxCreateStructArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                              binding->fields, names);
    struct guard guard = {binding->callback ? mxDuplicateArray(inputs[binding->inputs]) : NULL};
    for (size_t index = 0; index < count; ++index) {
        double args[6] = {0};
        double values[7] = {0};
        rm_sky_error_detail detail = {0};
        for (int a = 0; a < binding->inputs; ++a) {
            args[a] = mxGetPr(inputs[a])[index];
        }
        const int32_t code = binding->call(args, values, &detail, &guard);
        if (code != 0) {
            char identifier[80];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:sky:%s",
                           rm_sky_error_kind_name(code));
            mxDestroyArray(out);
            if (guard.handle != NULL) {
                mxDestroyArray(guard.handle);
            }
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
            return NULL;
        }
        if (binding->fields == 0) {
            mxGetPr(out)[index] = values[0];
        } else {
            for (int f = 0; f < binding->fields; ++f) {
                mxSetFieldByNumber(out, (mwIndex)index, f, mxCreateDoubleScalar(values[f]));
            }
        }
    }
    if (guard.handle != NULL) {
        mxDestroyArray(guard.handle);
    }
    return out;
}
static void validate(const struct binding *binding, int nrhs, const mxArray *prhs[])
{
    if (nrhs != binding->inputs + 1 + binding->callback) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Wrong input count");
    }
    if (binding->callback && !mxIsClass(prhs[nrhs - 1], "function_handle")) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "body: expected a function handle");
    }
    for (int a = 1; a <= binding->inputs; ++a) {
        if (!mxIsDouble(prhs[a]) || mxIsComplex(prhs[a]) || mxIsSparse(prhs[a]) ||
            mxGetNumberOfDimensions(prhs[a]) != mxGetNumberOfDimensions(prhs[1]) ||
            memcmp(mxGetDimensions(prhs[a]), mxGetDimensions(prhs[1]),
                   (size_t)mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Expected matching full real doubles");
        }
    }
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1 ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Expected a function name and one output");
        return;
    }
    if (nrhs == 1 && strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_sky_version());
        return;
    }
    if (nrhs == 1 && strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)(count + 1));
        for (size_t i = 0; i < count; ++i) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(bindings[i].name));
        }
        mxSetCell(plhs[0], (mwIndex)count, mxCreateString("version"));
        return;
    }
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(name, bindings[i].name) == 0) {
            validate(&bindings[i], nrhs, prhs);
            plhs[0] = evaluate(&bindings[i], prhs + 1);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Unknown function: %s", name);
}
