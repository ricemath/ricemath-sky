function test_errors()
    % TEST_ERRORS Given invalid inputs, both output forms preserve the C detail.
    % Copyright (c) 2026 Kevin J. Rice
    test_replay(true);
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
