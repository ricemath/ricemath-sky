function test_constellations()
    % TEST_CONSTELLATIONS Given the oracle rows, the wrappers return the C results and errors.
    % Copyright (c) 2026 Kevin J. Rice
    path = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'fixtures', ...
                    'constellations.tsv');
    lines = ostrsplit(fileread(path), sprintf('\n'));
    count = 0;
    skipped = 0;
    for index = 1:numel(lines)
        if isempty(lines{index}) || lines{index}(1) == '#' || strncmp(lines{index}, 'function', 8)
            continue
        end
        fields = ostrsplit(lines{index}, sprintf('\t'));
        % A null row pointer has no MATLAB form: the table is always an array.
        if strncmp(fields{6}, 'NULL', 4)
            skipped = skipped + 1;
            continue
        end
        check_row(fields);
        count = count + 1;
    end
    assert(count > 50, 'Too few fixture rows replayed');
    fprintf('MATLAB constellation replay: %d rows, %d skipped (null pointer)\n', count, skipped);
end

function check_row(fields)
    % CHECK_ROW Call one wrapper and compare its status, detail and packed label.
    name = fields{1};
    table = parse_table(fields{6});
    args = {str2double(fields{3}), str2double(fields{4})};
    if strcmp(name, 'constellation_at')
        args{end + 1} = str2double(fields{5});
    end
    action = str2func(['ricemath.sky.' name]);
    [value, err] = action(args{:}, table);
    label = sprintf('%s %s', name, fields{2});
    if strcmp(fields{7}, '-')
        assert(isempty(err), label);
        assert(value.abbreviation, pack(fields{8}), label);
        assert(value.has_match, double(~strcmp(fields{8}, '-')), label);
        return
    end
    assert(isempty(value) && isstruct(err), label);
    assert(err.kind_name, 'invalid_input', label);
    assert(mod(err.status, 256), 1, label);
    assert(err.field, strrep(fields{7}, 'InvalidInput:', ''), label);
    assert(err.code, err.status, label);
    failed = false;
    try
        action(args{:}, table);
    catch caught
        failed = true;
        assert(caught.identifier, 'ricemath:sky:invalid_input', label);
        assert(caught.message, err.message, label);
    end
    assert(failed, [label ': one-output form did not throw']);
end

function table = parse_table(text)
    % PARSE_TABLE Rows are ra_low,ra_high,dec_low,label joined by semicolons; a dash is empty.
    table = zeros(0, 4);
    if strcmp(text, '-')
        return
    end
    parts = ostrsplit(text, ';');
    table = zeros(numel(parts), 4);
    for index = 1:numel(parts)
        cells = ostrsplit(parts{index}, ',');
        table(index, :) = [str2double(cells(1:3)), pack(cells{4})];
    end
end

function value = pack(label)
    % PACK Three label bytes as 65536*a + 256*b + c; a dash (no match) is 0.
    if strcmp(label, '-')
        value = 0;
    else
        value = [65536 256 1] * double(label(:));
    end
end

%!test
%! test_constellations();

%!test
%! % Row arrays broadcast over the point inputs; one table serves every point.
%! table = [0 2*pi 0.3 65536*78 + 256*101 + 97; ...
%!          0 2*pi -1.5707963267948966 65536*83 + 256*116 + 104];
%! [value, err] = ricemath.sky.constellation_at_b1875([1 2; 3 4], 0.5, table);
%! assert(isempty(err));
%! assert(size(value), [2 2]);
%! assert([value.has_match], ones(1, 4));

%!test
%! % An empty table is valid and matches nothing.
%! [value, err] = ricemath.sky.constellation_at_b1875(1, 0.5, []);
%! assert(isempty(err));
%! assert(value.has_match, 0);

%!error <N x 4> ricemath.sky.constellation_at_b1875(1, 0.5, [1 2 3]);
