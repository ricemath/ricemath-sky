/* Stateless MATLAB/Octave gateway. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_sky.h"
#include "ricemath_sky_batch.h"
#include "ricemath_sky_uncertain.h"
struct binding {
    const char *name;
    int inputs;
    int fields;
    const char *names[24];
    int32_t (*call)(const double *, double *, rm_sky_error_detail *, void *);
    int callbacks;
    int rows;
};
struct measured_binding {
    const char *name;
    int inputs; /* all plain inputs, in plain order */
    int measured; /* the real inputs that may carry a std_dev */
    int outputs;
    const char *names[8];
    const char *input_names[8];
    int32_t (*call)(const double *, const double *, double *, double *, int32_t *, double *,
                    rm_sky_error_detail *);
};
struct guard {
    mxArray *handles[2];
    int32_t status;
    const rm_sky_constellation_boundary *rows;
    size_t count;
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
#include "sun_times_binding.h"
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
/* Read an N x 4 table (ra_low, ra_high, dec_low, packed label) into C rows. */
static int read_rows(const mxArray *table, int argument, struct guard *guard,
                     rm_sky_error_detail *detail)
{
    static const rm_sky_constellation_boundary none[1] = {{0.0, 0.0, 0.0, {0, 0, 0}}};
    const size_t count = mxGetM(table) * (mxGetN(table) == 0 ? 0 : 1);
    const double *data = mxGetPr(table);
    rm_sky_constellation_boundary *rows = NULL;
    guard->rows = none;
    guard->count = 0;
    if (count == 0) {
        return 1;
    }
    rows = mxMalloc(count * sizeof(*rows));
    for (size_t r = 0; r < count; ++r) {
        const double label = data[3 * count + r];
        if (!integer_input(label, 0.0, 16777215.0, "boundaries", argument, detail)) {
            return 0;
        }
        const uint32_t packed = (uint32_t)label;
        rows[r].ra_low = data[r];
        rows[r].ra_high = data[count + r];
        rows[r].dec_low = data[2 * count + r];
        rows[r].abbreviation[0] = (uint8_t)(packed >> 16);
        rows[r].abbreviation[1] = (uint8_t)((packed >> 8) & 255U);
        rows[r].abbreviation[2] = (uint8_t)(packed & 255U);
    }
    guard->rows = rows;
    guard->count = count;
    return 1;
}
static mxArray *evaluate(const struct binding *binding, const mxArray *inputs[], mxArray **error_out)
{
    const mxArray *shape = inputs[0];
    const size_t count = mxGetNumberOfElements(shape);
    const char *names[24] = {NULL};
    for (int f = 0; f < binding->fields; ++f) { names[f] = binding->names[f]; }
    mxArray *out = binding->fields == 0
        ? mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                               mxDOUBLE_CLASS, mxREAL)
        : mxCreateStructArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                              binding->fields, names);
    struct guard guard = {{NULL, NULL}, 0, NULL, 0};
    for (int h = 0; h < binding->callbacks && h < 2; ++h) {
        guard.handles[h] = mxDuplicateArray(inputs[binding->inputs + h]);
    }
    if (binding->rows) {
        rm_sky_error_detail bad = {0};
        if (!read_rows(inputs[binding->inputs], binding->inputs, &guard, &bad)) {
            return failed_result(out, &guard, error_out, &bad);
        }
    }
    for (size_t index = 0; index < count; ++index) {
        double args[7] = {0};
        double values[24] = {0};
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
/* One measured output: value, std_dev and the gradient row (NaN everywhere when unavailable). */
static mxArray *measured_field(double value, double std_dev, const double *grad, int count,
                               int available)
{
    const char *names[] = {"value", "std_dev", "gradient"};
    mxArray *out = mxCreateStructMatrix(1, 1, 3, names);
    mxArray *gradient = mxCreateDoubleMatrix(1, (mwSize)count, mxREAL);
    for (int i = 0; i < count; ++i) {
        mxGetPr(gradient)[i] = available ? grad[i] : (double)NAN;
    }
    mxSetField(out, 0, "value", mxCreateDoubleScalar(available ? value : (double)NAN));
    mxSetField(out, 0, "std_dev", mxCreateDoubleScalar(available ? std_dev : (double)NAN));
    mxSetField(out, 0, "gradient", gradient);
    return out;
}
/* Build the measured result; `unavailable` collects a reason for each output without a slope. */
static mxArray *measured_result(const struct measured_binding *binding, const double *ov,
                                const double *os, const int32_t *on, const double *og)
{
    const int count = binding->outputs;
    const int flat = count == 1 && strcmp(binding->names[0], "value") == 0;
    mxArray *out = flat ? NULL : mxCreateStructMatrix(1, 1, 0, NULL);
    mxArray *reasons = mxCreateStructMatrix(1, 1, 0, NULL);
    int lost = 0;
    for (int k = 0; k < count; ++k) {
        const int kind = on[k] & 255;
        const int at = (on[k] >> 8) - 1;
        const char *input = at >= 0 && at < binding->measured ? binding->input_names[at] : "";
        char reason[160];
        mxArray *field = measured_field(ov[k], os[k], og + (size_t)k * (size_t)binding->measured,
                                        binding->measured, kind != RM_SKY_NOTE_UNAVAILABLE);
        if (kind == RM_SKY_NOTE_UNAVAILABLE) {
            (void)snprintf(reason, sizeof(reason), "no single slope with respect to %s", input);
            mxSetFieldByNumber(reasons, 0, mxAddField(reasons, binding->names[k]),
                               mxCreateString(reason));
            ++lost;
        } else if (kind == RM_SKY_NOTE_NEAR_LIMIT) {
            mexWarnMsgIdAndTxt("ricemath:sky:near_limit", "%s: near_limit: input %s is near a limit",
                               binding->name, input);
        }
        if (flat) {
            out = field;
        } else {
            mxSetFieldByNumber(out, 0, mxAddField(out, binding->names[k]), field);
        }
    }
    if (lost > 0) {
        const int slot = mxAddField(out, "unavailable");
        mxSetFieldByNumber(out, 0, slot, reasons);
    } else {
        mxDestroyArray(reasons);
    }
    return out;
}
/* measured, name, values, std_devs: scalar real inputs in plain order, std_dev 0 when exact. */
static void measured_call(int nlhs, mxArray *plhs[], const mxArray *prhs[], size_t found)
{
    const struct measured_binding *binding = &measured_bindings[found];
    double ov[8] = {0};
    double os[8] = {0};
    int32_t on[8] = {0};
    double og[64] = {0};
    rm_sky_error_detail detail = {0};
    const int32_t code = binding->call(mxGetPr(prhs[2]), mxGetPr(prhs[3]), ov, os, on, og, &detail);
    if (code != 0) {
        struct guard none = {{NULL, NULL}, 0, NULL, 0};
        plhs[0] = failed_result(mxCreateDoubleMatrix(0, 0, mxREAL), &none,
                                nlhs == 2 ? &plhs[1] : NULL, &detail);
        return;
    }
    plhs[0] = measured_result(binding, ov, os, on, og);
}
static void measured_entry(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    const size_t count = sizeof(measured_bindings) / sizeof(measured_bindings[0]);
    if (nrhs != 4 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Expected a name, values and std_devs");
        return;
    }
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(name, measured_bindings[i].name) != 0) {
            continue;
        }
        for (int a = 2; a <= 3; ++a) {
            if (!mxIsDouble(prhs[a]) || mxIsComplex(prhs[a]) || mxIsSparse(prhs[a]) ||
                mxGetNumberOfElements(prhs[a]) != (size_t)measured_bindings[i].inputs) {
                mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Expected one real scalar per input");
                return;
            }
        }
        measured_call(nlhs, plhs, prhs, i);
        return;
    }
    mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "No measured form: %s", name);
}
static void validate(const struct binding *binding, int nrhs, const mxArray *prhs[])
{
    if (nrhs != binding->inputs + 1 + binding->callbacks + binding->rows) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Wrong input count");
    }
    for (int h = binding->inputs + 1; h < nrhs && binding->rows == 0; ++h) {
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
static void validate_table(const struct binding *binding, const mxArray *prhs[])
{
    const mxArray *table = prhs[binding->inputs + 1];
    if (!mxIsDouble(table) || mxIsComplex(table) || mxIsSparse(table) ||
        mxGetNumberOfDimensions(table) != 2 ||
        (mxGetNumberOfElements(table) != 0 && mxGetN(table) != 4)) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Expected an N x 4 full real table");
    }
}
static const struct binding *find_binding(const char *name)
{
    if (strcmp(name, "sun_times") == 0) {
        return &sun_times_binding;
    }
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(name, bindings[i].name) == 0) {
            return &bindings[i];
        }
    }
    return NULL;
}
typedef int32_t (*batch_one)(const double *, size_t, double *, size_t, rm_sky_error_detail *);
typedef int32_t (*batch_two)(const double *, size_t, const double *, size_t, double *, size_t,
                             rm_sky_error_detail *);
struct batch_binding {
    const char *name;
    batch_one one;
    batch_two two;
};
static const struct batch_binding batch_bindings[] = {
    {"mean_obliquity", rm_sky_mean_obliquity_batch, NULL},
    {"greenwich_mean_sidereal_time", rm_sky_greenwich_mean_sidereal_time_batch, NULL},
    {"illuminated_fraction", rm_sky_illuminated_fraction_batch, NULL},
    {"tt_from_ut1", NULL, rm_sky_tt_from_ut1_batch},
    {"ut1_from_tt", NULL, rm_sky_ut1_from_tt_batch},
};
static const struct batch_binding *find_batch(const char *name)
{
    for (size_t i = 0; i < sizeof(batch_bindings) / sizeof(batch_bindings[0]); ++i) {
        if (strcmp(batch_bindings[i].name, name) == 0) {
            return &batch_bindings[i];
        }
    }
    return NULL;
}
/* batch(name, a) or batch(name, a, b): one call of the C batch function; the result keeps the
   shape of a. An element with an invalid input is NaN; the error is the first one, or empty. */
static void batch_entry(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    const struct batch_binding *binding = NULL;
    if (nrhs >= 3 && nrhs <= 4 && mxGetString(prhs[1], name, sizeof(name)) == 0) {
        binding = find_batch(name);
    }
    if (binding == NULL || nrhs != (binding->two != NULL ? 4 : 3)) {
        mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Unknown batch call");
        return;
    }
    const size_t count = mxGetNumberOfElements(prhs[2]);
    for (int i = 2; i < nrhs; ++i) {
        if (!mxIsDouble(prhs[i]) || mxIsComplex(prhs[i]) || mxGetNumberOfElements(prhs[i]) != count) {
            mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Batch inputs must be real double arrays of one size");
            return;
        }
    }
    plhs[0] = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[2]), mxGetDimensions(prhs[2]),
                                   mxDOUBLE_CLASS, mxREAL);
    rm_sky_error_detail detail;
    (void)memset(&detail, 0, sizeof(detail));
    const double *a = mxGetPr(prhs[2]);
    double *out = mxGetPr(plhs[0]);
    int32_t code;
    if (binding->two != NULL) {
        code = binding->two(a, count, mxGetPr(prhs[3]), count, out, count, &detail);
    } else {
        code = binding->one(a, count, out, count, &detail);
    }
    if (code != 0) {
        char identifier[80];
        char message[256];
        error_message(&detail, message, sizeof(message));
        (void)snprintf(identifier, sizeof(identifier), "ricemath:sky:%s", rm_sky_error_kind_name(detail.code));
        if (nlhs < 2) {
            mexErrMsgIdAndTxt(identifier, "%s", message);
            return;
        }
        mxDestroyArray(plhs[1]);
        plhs[1] = error_result(&detail, message);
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
        plhs[0] = mxCreateCellMatrix(1, (mwSize)(count + 2));
        for (size_t i = 0; i < count; ++i) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(bindings[i].name));
        }
        mxSetCell(plhs[0], (mwIndex)count, mxCreateString("version"));
        mxSetCell(plhs[0], (mwIndex)(count + 1), mxCreateString("sun_times"));
        return;
    }
    if (strcmp(name, "batch") == 0) {
        batch_entry(nlhs, plhs, nrhs, prhs);
        return;
    }
    if (strcmp(name, "measured") == 0) {
        measured_entry(nlhs, plhs, nrhs, prhs);
        return;
    }
    const struct binding *binding = find_binding(name);
    if (binding != NULL) {
        validate(binding, nrhs, prhs);
        if (binding->rows) {
            validate_table(binding, prhs);
        }
        plhs[0] = evaluate(binding, prhs + 1, nlhs == 2 ? &plhs[1] : NULL);
        return;
    }
    mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Unknown function: %s", name);
}
