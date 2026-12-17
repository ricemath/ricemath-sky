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
    const char *names[16];
    int32_t (*call)(const double *, double *, rm_sky_error_detail *, void *);
    int callbacks;
};
struct guard {
    mxArray *handles[2];
    int32_t status;
};
/* Call one guarded user handle for `count` real scalars; the handle catches every error,
 * so none unwinds through the library. */
static int32_t call_handle(struct guard *guard, int which, double jd_tt, int count, double *values)
{
    mxArray *input[2] = {guard->handles[which], mxCreateDoubleScalar(jd_tt)};
    mxArray *result[3] = {NULL, NULL, NULL};
    guard->status = mexCallMATLAB(count, result, 2, input, "feval") == 0 ? 0 : 1;
    for (int i = 0; i < count; ++i) {
        if (guard->status == 0 &&
            (!mxIsDouble(result[i]) || mxIsComplex(result[i]) || mxIsSparse(result[i]) ||
             mxGetNumberOfElements(result[i]) != 1)) {
            guard->status = 1;
        }
        if (guard->status == 0) {
            values[i] = mxGetScalar(result[i]);
        }
        if (result[i] != NULL) {
            mxDestroyArray(result[i]);
        }
    }
    mxDestroyArray(input[1]);
    return guard->status;
}
static int32_t body_adapter(void *ctx, double jd_tt, rm_sky_body_state *out)
{
    double values[3] = {0};
    const int32_t status = call_handle(ctx, 0, jd_tt, 3, values);
    if (status == 0) {
        out->right_ascension = values[0];
        out->declination = values[1];
        out->standard_altitude = values[2];
    }
    return status;
}
static int32_t distance_adapter(void *ctx, double jd_tt, double *out)
{
    double value = 0;
    const int32_t status = call_handle(ctx, 0, jd_tt, 1, &value);
    if (status == 0) {
        *out = value;
    }
    return status;
}
static int32_t position(void *ctx, int which, double jd_tt, rm_sky_sky_position *out)
{
    double values[3] = {0};
    const int32_t status = call_handle(ctx, which, jd_tt, 3, values);
    if (status == 0) {
        out->right_ascension = values[0];
        out->declination = values[1];
        out->distance = values[2];
    }
    return status;
}
static int32_t sun_adapter(void *ctx, double jd_tt, rm_sky_sky_position *out)
{
    return position(ctx, 0, jd_tt, out);
}
static int32_t planet_adapter(void *ctx, double jd_tt, rm_sky_sky_position *out)
{
    return position(ctx, 1, jd_tt, out);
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
static void error_message(const rm_sky_error_detail *detail, char *message, size_t length)
{
    const char *kind = rm_sky_error_kind_name(detail->code);
    if (rm_sky_error_kind(detail->code) == RM_SKY_INVALID_INPUT) {
        (void)snprintf(message, length, "invalid input %s: %s", detail->field, detail->reason);
    } else if (rm_sky_error_kind(detail->code) == RM_SKY_NO_VALUE) {
        (void)snprintf(message, length, "no value: %s", detail->reason);
    } else if (rm_sky_error_kind(detail->code) == RM_SKY_NO_CONVERGENCE) {
        (void)snprintf(message, length, "no convergence: %s", detail->reason);
    } else {
        (void)snprintf(message, length, "%s: %s", kind, detail->reason);
    }
}
static mxArray *error_result(const rm_sky_error_detail *detail, const char *message)
{
    const char *names[] = {"status", "kind_name", "message", "code", "set", "field", "reason"};
    const char *optional[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double values[] = {detail->expected_value, detail->found_value};
    mxArray *out = mxCreateStructMatrix(1, 1, 7, names);
    mxSetField(out, 0, "status", mxCreateDoubleScalar(detail->code));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_sky_error_kind_name(detail->code)));
    mxSetField(out, 0, "message", mxCreateString(message));
    mxSetField(out, 0, "code", mxCreateDoubleScalar(detail->code));
    mxSetField(out, 0, "set", mxCreateDoubleScalar(detail->set));
    mxSetField(out, 0, "field", mxCreateString(detail->field));
    mxSetField(out, 0, "reason", mxCreateString(detail->reason));
    for (unsigned int i = 0; i < 5; ++i) {
        if ((detail->set & (1U << i)) != 0) {
            mxArray *value;
            if (i < 3) {
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(value) = integers[i];
            } else {
                value = mxCreateDoubleScalar(values[i - 3]);
            }
            const int field = mxAddField(out, optional[i]);
            mxSetFieldByNumber(out, 0, field, value);
        }
    }
    return out;
}
static void release(struct guard *guard)
{
    for (int h = 0; h < 2; ++h) {
        if (guard->handles[h] != NULL) {
            mxDestroyArray(guard->handles[h]);
        }
    }
}
static mxArray *failed_result(mxArray *out, struct guard *guard, mxArray **error_out,
                              const rm_sky_error_detail *detail)
{
    char identifier[80];
    char message[256];
    error_message(detail, message, sizeof(message));
    (void)snprintf(identifier, sizeof(identifier), "ricemath:sky:%s",
                   rm_sky_error_kind_name(detail->code));
    mxDestroyArray(out);
    release(guard);
    if (error_out != NULL) {
        mxDestroyArray(*error_out);
        *error_out = error_result(detail, message);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    mexErrMsgIdAndTxt(identifier, "%s", message);
    return NULL;
}
static mxArray *evaluate(const struct binding *binding, const mxArray *inputs[], mxArray **error_out)
{
    const mxArray *shape = inputs[0];
    const size_t count = mxGetNumberOfElements(shape);
    const char *names[16] = {NULL};
    for (int f = 0; f < binding->fields; ++f) { names[f] = binding->names[f]; }
    mxArray *out = binding->fields == 0
        ? mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                               mxDOUBLE_CLASS, mxREAL)
        : mxCreateStructArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                              binding->fields, names);
    struct guard guard = {{NULL, NULL}, 0};
    for (int h = 0; h < binding->callbacks && h < 2; ++h) {
        guard.handles[h] = mxDuplicateArray(inputs[binding->inputs + h]);
    }
    for (size_t index = 0; index < count; ++index) {
        double args[7] = {0};
        double values[16] = {0};
        rm_sky_error_detail detail = {0};
        for (int a = 0; a < binding->inputs; ++a) {
            args[a] = mxGetPr(inputs[a])[index];
        }
        const int32_t code = binding->call(args, values, &detail, &guard);
        if (code != 0) {
            return failed_result(out, &guard, error_out, &detail);
        }
        if (binding->fields == 0) {
            mxGetPr(out)[index] = values[0];
        } else {
            for (int f = 0; f < binding->fields; ++f) {
                mxSetFieldByNumber(out, (mwIndex)index, f, mxCreateDoubleScalar(values[f]));
            }
        }
    }
    release(&guard);
    return out;
}
static void validate(const struct binding *binding, int nrhs, const mxArray *prhs[])
{
    if (nrhs != binding->inputs + 1 + binding->callbacks) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Wrong input count");
    }
    for (int h = binding->inputs + 1; h < nrhs; ++h) {
        if (!mxIsClass(prhs[h], "function_handle")) {
            mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Expected a function handle");
        }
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
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1 ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Expected a function name and at most two outputs");
        return;
    }
    if (nlhs == 2) {
        plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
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
            plhs[0] = evaluate(&bindings[i], prhs + 1, nlhs == 2 ? &plhs[1] : NULL);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Unknown function: %s", name);
}
