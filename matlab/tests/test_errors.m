function test_errors()
    % TEST_ERRORS Given invalid inputs, both output forms preserve the C detail.
    % Copyright (c) 2026 Kevin J. Rice
    test_replay(true);
    [result, err] = ricemath.sky.delta_t(NaN);
    assert(isempty(result));
    assert(err.status, 257);
    assert(err.kind_name, 'invalid_input');
    assert(err.field, 'year');
    assert(err.reason, 'must be finite and in [-9999, 9999]');
    assert(err.message, ['invalid input year: ' err.reason]);
    assert(err.set, 0);
    assert(~isfield(err, 'expected'));
    try
        ricemath.sky.delta_t(NaN);
        error('test:missing', 'Expected an error');
    catch caught
        assert(caught.identifier, 'ricemath:sky:invalid_input');
        assert(caught.message, err.message);
    end
    [result, err] = ricemath.sky.delta_t([2000, NaN]);
    assert(isempty(result) && isstruct(err));
    [result, err] = ricemath.sky.delta_t(2000);
    assert(result, ricemath.sky.delta_t(2000));
    assert(isempty(err));
    [version, err] = ricemath.sky.version();
    assert(ischar(version) && isempty(err));
    [result, err] = ricemath_sky_mex('delta_t', NaN);
    assert(isempty(result) && err.status == 257);
end

%!test
%! test_errors();
