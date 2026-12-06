function test_replay(errors_only)
    % TEST_REPLAY Given native rows, wrappers preserve every status, bit and detail.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        errors_only = false;
    end
    path = getenv('RICEMATH_SKY_RESULTS');
    assert(~isempty(path), 'RICEMATH_SKY_RESULTS must name the native fixture results');
    streams = {fileread(path)};
    target = getenv('CARGO_TARGET_DIR');
    if isempty(target)
        target = 'target';
    end
    native = fullfile(target, 'debug', 'examples', 'fixture_results');
    [status, output] = system(['"' native '" --matlab']);
    assert(status == 0, output);
    streams{2} = output;
    seen = {};
    kinds = [];
    differences = {};
    count = 0;
    for stream = 1:numel(streams)
        lines = strsplit(strtrim(streams{stream}), '\n');
        assert(strcmp(lines{end}, sprintf('END %d', numel(lines) - 1)), 'END count differs');
        for index = 1:numel(lines) - 1
            fields = strsplit(lines{index}, '\t', 'collapsedelimiters', false);
            assert(strcmp(fields{1}, 'R') && numel(fields) >= 7, 'Invalid native R line');
            code = str2double(fields{5});
            kind = mod(code, 256);
            if errors_only && (code == 0 || any(kinds == kind) || numel(fields) == 7)
                continue
            end
            kinds(end + 1) = kind;
            seen{end + 1} = fields{2};
            count = count + 1;
            try
                check_row(fields);
            catch caught
                differences{end + 1} = sprintf('%s %s: %s', fields{3}, fields{2}, caught.message);
            end
        end
    end
    if ~errors_only
        bound = ricemath_sky_mex('functions');
        assert(isempty(setdiff(bound, [seen, {'version'}])), 'Bound function has no R line');
        fprintf('MATLAB replay: %d rows, %d functions, %d differences\n', ...
                count, numel(unique(seen)), numel(differences));
    end
    for index = 1:min(10, numel(differences))
        fprintf('%s\n', differences{index});
    end
    assert(isempty(differences), 'Native replay differs');
    assert(~errors_only || ~isempty(kinds), 'No error kinds tested');
end

function check_row(fields)
    % CHECK_ROW Compare a public wrapper with the independent native call.
    % Copyright (c) 2026 Kevin J. Rice
    args = num2cell(hex_values(fields{4}));
    if strcmp(fields{2}, 'rise_transit_set')
        state = [args{5:7}];
        args = [args(1:4), {@(jd_tt) deal(state(1), state(2), state(3))}];
    end
    action = str2func(['ricemath.sky.' fields{2}]);
    [value, err] = action(args{:});
    code = str2double(fields{5});
    if code == 0
        assert(isempty(err));
        if isstruct(value)
            value = cell2mat(struct2cell(value)).';
        end
        expected = hex_values(fields{6});
        assert(typecast(value(:), 'uint64'), typecast(expected(:), 'uint64'));
        return
    end
    assert(isempty(value) && isstruct(err));
    assert(err.status, code);
    assert(err.code, code);
    expected_field = fields{7};
    if strcmp(expected_field, '-')
        expected_field = '';
    end
    assert(err.field, expected_field);
    if numel(fields) > 7
        check_detail(err, fields);
    end
    caught_error = false;
    try
        action(args{:});
    catch caught
        caught_error = true;
        assert(caught.identifier, ['ricemath:sky:' err.kind_name]);
        assert(caught.message, err.message);
    end
    assert(caught_error, 'One-output form did not throw');
end

function check_detail(err, fields)
    % CHECK_DETAIL Presence bits determine which optional detail fields exist.
    % Copyright (c) 2026 Kevin J. Rice
    assert(err.reason, fields{8});
    assert(err.set, str2double(fields{9}));
    names = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for index = 1:5
        present = bitand(uint32(err.set), bitshift(uint32(1), index - 1)) ~= 0;
        assert(isfield(err, names{index}), present);
        if present && index <= 3
            assert(err.(names{index}), uint64(str2double(fields{9 + index})));
        elseif present
            assert(typecast(err.(names{index}), 'uint64'), ...
                   typecast(hex_values(fields{9 + index}), 'uint64'));
        end
    end
    kinds = {'invalid_input', 'no_value', 'no_convergence'};
    kind = mod(err.status, 256);
    assert(err.kind_name, kinds{kind});
    if kind == 1
        message = ['invalid input ' err.field ': ' err.reason];
    else
        message = [strrep(kinds{kind}, '_', ' ') ': ' err.reason];
    end
    assert(err.message, message);
end

function values = hex_values(text)
    % HEX_VALUES A dash is absent; decode all other fields without rounding bits.
    % Copyright (c) 2026 Kevin J. Rice
    if strcmp(text, '-') || isempty(text)
        values = [];
        return
    end
    parts = strsplit(text, ',');
    values = zeros(1, numel(parts));
    for index = 1:numel(parts)
        assert(numel(parts{index}) == 16, 'Invalid hexadecimal field');
        high = uint64(hex2dec(parts{index}(1:8)));
        low = uint64(hex2dec(parts{index}(9:16)));
        values(index) = typecast(bitor(bitshift(high, 32), low), 'double');
    end
end

%!test
%! test_replay();

%!test
%! saved = getenv('RICEMATH_SKY_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_SKY_RESULTS', '');
%!   fail('test_replay()', 'RICEMATH_SKY_RESULTS');
%! unwind_protect_cleanup
%!   setenv('RICEMATH_SKY_RESULTS', saved);
%! end_unwind_protect
