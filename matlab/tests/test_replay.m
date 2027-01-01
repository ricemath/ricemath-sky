function test_replay(errors_only)
    % TEST_REPLAY Given native rows, wrappers preserve every status, bit and detail.
    % Copyright (c) 2026 Kevin J. Rice
    errors_only = nargin > 0 && errors_only;
    path = getenv('RICEMATH_SKY_RESULTS');
    assert(~isempty(path), 'RICEMATH_SKY_RESULTS must name the native fixture results');
    persistent output
    if isempty(output)
        command = ['nice -n 10 cargo run --offline --locked -j 2 --release --quiet ' ...
                   '-p ricemath-sky-wasm --example fixture_results -- --matlab'];
        [status, output] = system(command);
        assert(status == 0, output);
    end
    streams = {fileread(path), output};
    seen = {};
    kinds = [];
    differences = {};
    count = 0;
    batches = struct();
    for stream = 1:numel(streams)
        lines = ostrsplit(strtrim(streams{stream}), sprintf('\n'));
        assert(strcmp(lines{end}, sprintf('END %d', numel(lines) - 1)), 'END count differs');
        for index = 1:numel(lines) - 1
            fields = ostrsplit(lines{index}, sprintf('\t'));
            assert(strcmp(fields{1}, 'R') && numel(fields) >= 7, 'Invalid native R line');
            code = str2double(fields{5});
            kind = mod(code, 256);
            if errors_only && (code == 0 || any(kinds == kind) || numel(fields) == 7)
                continue
            end
            kinds(end + 1) = kind;
            seen{end + 1} = fields{2};
            count = count + 1;
            if code == 0 && ~any(strcmp(fields{2}, callback_functions()))
                name = fields{2};
                if ~isfield(batches, name)
                    batches.(name) = {};
                end
                batches.(name){end + 1} = fields;
                continue
            end
            try
                check_row(fields);
            catch caught
                differences{end + 1} = sprintf('%s %s: %s', fields{3}, fields{2}, caught.message);
            end
        end
    end
    finish_replay(batches, differences, seen, count, errors_only);
end

function finish_replay(batches, differences, seen, count, errors_only)
    % FINISH_REPLAY Report batch differences and require coverage of the bound functions.
    names = fieldnames(batches);
    for index = 1:numel(names)
        try
            differences = [differences, check_batch(batches.(names{index}))];
        catch caught
            differences{end + 1} = caught.message;
        end
    end
    if ~errors_only
        bound = ricemath_sky_mex('functions');
        % Calendar-day records use generated clock-hour rows with their own tolerances.
        test_sun_times();
        seen{end + 1} = 'sun_times';
        % local_solar_eclipse has no native R line; test_local_eclipse checks it.
        % The constellation functions take row tables; test_constellations replays their fixture.
        elsewhere = {'version', 'local_solar_eclipse', 'constellation_at', ...
                     'constellation_at_b1875'};
        assert(isempty(setdiff(bound, [seen, elsewhere])), 'Bound function has no R line');
        fprintf('MATLAB replay: %d rows, %d functions, %d differences\n', ...
                count, numel(unique(seen)), numel(differences));
    end
    for index = 1:min(10, numel(differences))
        fprintf('%s\n', differences{index});
    end
    assert(isempty(differences), 'Native replay differs');
    assert(~errors_only || count > 0, 'No error kinds tested');
end

function differences = check_batch(rows)
    % CHECK_BATCH Broadcast successful rows together; each element still calls the C core.
    args = zeros(numel(hex_values(rows{1}{4})), numel(rows));
    bits = zeros(numel(hex_values(rows{1}{6})), numel(rows), 'uint64');
    for index = 1:numel(rows)
        args(:, index) = hex_values(rows{index}{4});
        bits(:, index) = typecast(hex_values(rows{index}{6}), 'uint64');
    end
    cells = num2cell(args, 2);
    [value, err] = feval(['ricemath.sky.' rows{1}{2}], cells{:});
    assert(isempty(err));
    if isstruct(value)
        value = cell2mat(reshape(struct2cell(value), size(bits)));
    end
    actual = reshape(typecast(value(:), 'uint64'), size(bits));
    bad = find(any(actual ~= bits, 1));
    differences = cell(1, numel(bad));
    for index = 1:numel(bad)
        row = rows{bad(index)};
        differences{index} = sprintf('%s %s: result bits differ', row{3}, row{2});
    end
end

function check_row(fields)
    % CHECK_ROW Compare a public wrapper with the independent native call.
    args = num2cell(hex_values(fields{4}));
    if strcmp(fields{2}, 'rise_transit_set')
        state = [args{5:7}];
        args = [args(1:4), {@(jd_tt) deal(state(1), state(2), state(3))}];
    end
    if strcmp(fields{2}, 'next_apsis_search')
        args = [args, {@event_distance}];
    elseif strcmp(fields{2}, 'planet_transit_search')
        args = [args, {@(jd_tt) deal(0, 0, 1), @event_planet}];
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
    assert(err.field, strrep(fields{7}, '-', ''));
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

function names = callback_functions()
    % CALLBACK_FUNCTIONS Rows that need function handles are replayed one at a time.
    names = {'rise_transit_set', 'next_apsis_search', 'planet_transit_search'};
end

% The two callbacks repeat the plain arithmetic of the native rows (fixture_results.rs).
function distance = event_distance(jd_tt)
    % EVENT_DISTANCE Distance in au with its minimum at the event time.
    x = (jd_tt - 2451600.25) * 0.001;
    distance = 1 + x * x;
end

function [right_ascension, declination, distance] = event_planet(jd_tt)
    % EVENT_PLANET A planet that crosses the Sun at the event time.
    right_ascension = (jd_tt - 2451600.25) * 0.001;
    declination = 0.001;
    distance = 0.3;
end

function check_detail(err, fields)
    % CHECK_DETAIL Presence bits determine which optional detail fields exist.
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
    if strcmp(text, '-') || isempty(text)
        values = [];
        return
    end
    values = hex2num(char(ostrsplit(text, ','))).';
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
