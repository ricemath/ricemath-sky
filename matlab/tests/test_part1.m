function test_part1()
    % TEST_PART1 Check scalar bits, broadcasting, errors, version and wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    % Expected bits come from one Rust fixture_results run in this gate invocation.
    [status, output] = system('node --test matlab/tests/generator.mjs');
    assert(status == 0, output);
    rows = strsplit(fileread(getenv('RICEMATH_SKY_RESULTS')), '\n');
    for name = {'delta_t', 'mean_obliquity', 'illuminated_fraction'}
        matched = false;
        for index = 1:numel(rows)
            fields = strsplit(rows{index}, '\t');
            if numel(fields) == 7 && strcmp(fields{2}, name{1}) && strcmp(fields{5}, '0')
                input = typecast(hex_bits(fields{4}), 'double');
                actual = feval(['ricemath.sky.' name{1}], input);
                assert(typecast(actual, 'uint64'), hex_bits(fields{6}));
                matched = true;
                break
            end
        end
        assert(matched);
    end
    values = ricemath.sky.tt_from_ut1([2451545; 2451546], [60, 61, 62]);
    assert(size(values), [2, 3]);
    assert(values(2, 3), ricemath.sky.tt_from_ut1(2451546, 62));
    position = ricemath.sky.sun_position([2451545, 2451546]);
    assert(size(position), [1, 2]);
    assert(isfield(position, 'right_ascension'));
    assert(isempty(ricemath.sky.delta_t([])));
    assert(ricemath.sky.delta_t(single(2000)), ricemath.sky.delta_t(2000));
    assert_error(@() ricemath.sky.delta_t(NaN), 'ricemath:sky:invalid_input');
    assert_error(@() ricemath.sky.julian_day(2000.5, 1, 1), 'ricemath:sky:invalid_input');
    assert_error(@() ricemath.sky.delta_t(1i), 'ricemath:sky:invalid_input');
    assert_error(@() ricemath_sky_mex('delta_t'), 'ricemath:sky:invalid_input');
    assert_error(@() ricemath_sky_mex('unknown'), 'ricemath:sky:invalid_input');
    manifest = fileread('Cargo.toml');
    version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(ricemath.sky.version(), version{1});
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(listed), '\n');
    assert(sort(ricemath_sky_mex('functions')), sort([names {'sun_times'}]));
    assert(exist('matlab/src/+ricemath/+sky/sun_times.m', 'file'), 2);
    for index = 1:numel(names)
        assert(exist(fullfile('matlab/generated/+ricemath/+sky', [names{index} '.m']), 'file'), 2);
    end
end

function bits = hex_bits(value)
    % HEX_BITS Decode exact hexadecimal uint64 bits without double rounding.
    % Copyright (c) 2026 Kevin J. Rice
    bits = bitor(bitshift(uint64(hex2dec(value(1:8))), 32), uint64(hex2dec(value(9:16))));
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
%! test_part1();
