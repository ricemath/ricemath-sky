function test_uncertain()
    % TEST_UNCERTAIN Scalar measurement structs give the reference slopes.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    check_plain_unchanged();
    check_reference(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv'));
    check_invalid();
    check_jump_and_warning();
end

function point = measured(value, deviation)
    % MEASURED Build a measurement struct. Example: point = measured(2000, 1);
    point = struct('value', value, 'std_dev', deviation);
end

function check_plain_unchanged()
    % CHECK_PLAIN_UNCHANGED A plain call keeps its type and bits next to the measured call.
    plain = ricemath.sky.delta_t(2000);
    both = ricemath.sky.delta_t(measured(2000, 1));
    assert(isa(plain, 'double') && isscalar(plain));
    assert(isequal(both.value, plain) && both.std_dev > 0 && isequal(size(both.gradient), [1, 1]));
    exact = ricemath.sky.delta_t(measured(2000, 0));
    assert(exact.value == plain && exact.std_dev == 0);
end

function check_reference(path)
    % CHECK_REFERENCE Compare each gradient of the reference file with the measured call.
    % Example: check_reference('tests/data/uncertain_reference.tsv').
    lines = strsplit(fileread(path), '\n');
    seen = 0;
    for index = 1:numel(lines)
        line = lines{index};
        if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
            continue
        end
        cells = strsplit(line, '\t', 'CollapseDelimiters', false);
        x = str2double(cells(3:6));
        g = str2double(cells(7:10));
        x = x(~isnan(x));
        g = g(~isnan(g));
        args = arrayfun(@(v) measured(v, 1e-6), x, 'UniformOutput', false);
        result = ricemath.sky.(cells{1})(args{:});
        output = str2double(cells{2}) + 1;
        names = fieldnames(result);
        if isfield(result, 'gradient')
            record = result;
        else
            record = result.(names{output});
        end
        assert(all(abs(record.gradient - g) <= 1e-9 * abs(g) + 1e-12), cells{1});
        expected = sqrt(sum(g.^2)) * 1e-6;
        assert(abs(record.std_dev - expected) <= 1e-9 * abs(record.std_dev) + 1e-12);
        seen = seen + 1;
    end
    assert(seen > 0);
end

function check_invalid()
    % CHECK_INVALID A struct array, a bad std_dev and a double handle-free call give errors.
    bad = {repmat(measured(2000, 1), 1, 2), measured(2000, -1), measured(2000, NaN), ...
           measured(2000, Inf)};
    for index = 1:numel(bad)
        caught = '';
        try
            ricemath.sky.delta_t(bad{index});
        catch exception
            caught = exception.identifier;
        end
        assert(strcmp(caught, 'ricemath:sky:invalid_input'));
    end
    try
        ricemath.sky.delta_t(measured(2000, -1));
    catch exception
        assert(~isempty(strfind(exception.message, 'std_dev')));
    end
    [result, err] = ricemath.sky.delta_t(measured(1.0e9, 1));
    assert(isempty(result) && ~isempty(err));
end

function check_jump_and_warning()
    % CHECK_JUMP_AND_WARNING A seam names an error; a near limit keeps the result and warns.
    [result, err] = ricemath.sky.delta_t(measured(1900.001, 1));
    assert(isempty(result) && strcmp(err.kind_name, 'unavailable'));
    lastwarn('');
    result = ricemath.sky.geocentric_observer(measured(1.5707, 0.001), 100);
    [~, id] = lastwarn();
    assert(strcmp(id, 'ricemath:sky:near_limit') && isstruct(result));
    assert(~isfield(result, 'unavailable'));
end

%!test
%! test_uncertain();
