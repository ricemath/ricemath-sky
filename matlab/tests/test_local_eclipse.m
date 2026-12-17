function test_local_eclipse()
    % TEST_LOCAL_ECLIPSE Check local_solar_eclipse against the Rust reference rows.
    % Copyright (c) 2026 Kevin J. Rice
    % Rows come from tests/reference/local_solar_eclipse.tsv; the tolerance is the row's own.
    lines = strsplit(fileread('tests/reference/local_solar_eclipse.tsv'), '\n');
    names = struct('max', 'maximum_jd_tt', 'max_alt', 'maximum_sun_altitude', ...
                   'magnitude', 'magnitude', 'ratio', 'moon_sun_ratio', ...
                   'c1', 'first_contact_jd_tt', 'c1_alt', 'first_contact_sun_altitude', ...
                   'c2', 'second_contact_jd_tt', 'c2_alt', 'second_contact_sun_altitude', ...
                   'c3', 'third_contact_jd_tt', 'c3_alt', 'third_contact_sun_altitude', ...
                   'c4', 'fourth_contact_jd_tt', 'c4_alt', 'fourth_contact_sun_altitude');
    checked = 0;
    for index = 1:numel(lines)
        fields = strsplit(strtrim(lines{index}), '\t');
        skip = numel(fields) < 10 || fields{1}(1) == '#';
        skip = skip || ~strcmp(fields{1}, 'local_solar_eclipse');
        skip = skip || strcmp(fields{2}, 'variant');
        if skip
            continue
        end
        v = str2double(fields(3:7));
        out = ricemath.sky.local_solar_eclipse(v(1), v(2), v(3), v(4), v(5));
        want = str2double(fields{8});
        if strcmp(fields{2}, 'kind')
            % Reference kind: 0 none, 1 partial, 2 annular, 3 total; C kind is 0..2 with a flag.
            got = out.has_eclipse * (out.kind + 1);
            assert(got, want);
        else
            got = out.(names.(fields{2}));
            assert(abs(got - want) <= str2double(fields{10}));
        end
        checked = checked + 1;
    end
    assert(checked > 40);
    far = ricemath.sky.local_solar_eclipse(2460409.26 + 10, 69, 0.57, -1.69, 150);
    assert(far.has_eclipse, 0);
    assert(isnan(far.maximum_jd_tt));
    bad = @() ricemath.sky.local_solar_eclipse(NaN, 69, 0.5, 0, 0);
    assert_error(bad, 'ricemath:sky:invalid_input');
end

function assert_error(action, identifier)
    % ASSERT_ERROR Require the specified MATLAB error identifier.
    % Copyright (c) 2026 Kevin J. Rice
    caught = false;
    try
        action();
    catch exception
        caught = true;
        assert(exception.identifier, identifier);
    end
    assert(caught);
end

%!test
%! test_local_eclipse();
