function test_shapes()
    % TEST_SHAPES Check the callback, multi-output and error forms of the wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    % Expected bits come from one Rust fixture_results run in this gate invocation.
    rows = strsplit(fileread(getenv('RICEMATH_SKY_RESULTS')), '\n');
    matched = false;
    for index = 1:numel(rows)
        fields = strsplit(rows{index}, '\t');
        if numel(fields) == 7 && strcmp(fields{2}, 'rise_transit_set') && strcmp(fields{5}, '0')
            input = hex_values(fields{4});
            body = @(jd_tt) deal(input(5), input(6), input(7));
            actual = ricemath.sky.rise_transit_set(input(1), input(2), input(3), input(4), body);
            expected = hex_values(fields{6});
            names = {'rise', 'transit', 'set', 'has_rise', 'has_transit', 'has_set'};
            for field = 1:numel(names)
                assert(typecast(double(actual.(names{field})), 'uint64'), ...
                       typecast(expected(field), 'uint64'));
            end
            matched = true;
            break
        end
    end
    assert(matched);
    easter = ricemath.sky.gregorian_easter([2000, 2001]);
    assert([easter.month], [4, 4]);
    assert([easter.day], [23, 15]);
    radii = ricemath.sky.lunar_shadow_radii(2451545);
    assert(radii.umbra > 0 && radii.penumbra > radii.umbra);
    assert_error(@() ricemath.sky.gregorian_easter(2000.5), 'ricemath:sky:invalid_input');
    assert_error(@() ricemath.sky.rise_transit_set(2451545, 64, 0, 0, 1), ...
                 'ricemath:sky:invalid_input');
    still = @(jd_tt) deal(0.3, 0.1, -0.01);
    pair = ricemath.sky.rise_transit_set(2451545, 64, 0, [0, 1], still);
    assert(size(pair), [1, 2]);
    failing = @(jd_tt) error('user:failure', 'user function failed');
    assert_error(@() ricemath.sky.rise_transit_set(2451545, 64, 0, 0, failing), 'user:failure');
    vector = @(jd_tt) deal([0.3, 0.2], 0.1, -0.01);
    assert_error(@() ricemath.sky.rise_transit_set(2451545, 64, 0, 0, vector), ...
                 'ricemath:sky:invalid_input');
    complex_result = @(jd_tt) deal(1i, 0.1, -0.01);
    assert_error(@() ricemath.sky.rise_transit_set(2451545, 64, 0, 0, complex_result), ...
                 'ricemath:sky:invalid_input');
    % Planet events: errors of each handle and of the handle arguments reach the caller.
    assert_error(@() ricemath.sky.next_apsis_search(2451545, 0, 10, 1), ...
                 'ricemath:sky:invalid_input');
    assert_error(@() ricemath.sky.next_apsis_search(2451545, 0, 10, failing), 'user:failure');
    place = @(jd_tt) deal(0, 0, 1);
    assert_error(@() ricemath.sky.planet_transit_search(2451545, 2451546, 696000, 6052, ...
                                                        place, failing), 'user:failure');
    [~, err] = ricemath.sky.next_apsis_kepler(2451545, 2, 2451545, 0, 0.07, 0.387, 0.2);
    assert(err.field, 'apsis');
end

function values = hex_values(text)
    % HEX_VALUES Decode comma separated 16 digit hexadecimal doubles exactly.
    % Copyright (c) 2026 Kevin J. Rice
    parts = strsplit(text, ',');
    values = zeros(1, numel(parts));
    for index = 1:numel(parts)
        high = uint64(hex2dec(parts{index}(1:8)));
        low = uint64(hex2dec(parts{index}(9:16)));
        values(index) = typecast(bitor(bitshift(high, 32), low), 'double');
    end
end

function assert_error(action, identifier)
    % ASSERT_ERROR Require the specified error identifier.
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
%! test_shapes();
