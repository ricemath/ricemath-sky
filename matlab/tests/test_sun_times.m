function test_sun_times()
    % TEST_SUN_TIMES Replay generated clock-day events and check polar days.
    % Copyright (c) 2026 Kevin J. Rice
    % Given generated rows, when sun_times runs, then each event meets its tolerance.
    lines = strsplit(fileread('tests/data/whole_task.tsv'), '\n');
    checked = 0;
    for index = 1:numel(lines)
        row = strsplit(strtrim(lines{index}), '\t');
        if numel(row) ~= 10 || ~strcmp(row{1}, 'sun_times')
            continue
        end
        a = num2cell(str2double(row(3:8)));
        out = ricemath.sky.sun_times(a{:});
        field = row{2};
        if strcmp(row{9}, '-')
            assert(out.(['has_' field]), 0);
            assert(isnan(out.(field)));
        else
            assert(out.(['has_' field]), 1);
            assert(abs(out.(field) - str2double(row{9})) <= str2double(row{10}));
        end
        checked = checked + 1;
    end
    assert(checked, 45);
    summer = ricemath.sky.sun_times(2026, 6, 21, 1, 69.65, 18.96);
    winter = ricemath.sky.sun_times(2026, 12, 21, 1, 69.65, 18.96);
    assert([summer.kind summer.day_length], [1 24]);
    assert([winter.kind winter.day_length], [2 0]);
    [out, err] = ricemath.sky.sun_times(2026, 2, 31, 0, 0, 0);
    assert(~isempty(err));
    assert(err.field, 'day');
    assert(all(isnan(out(:))));
    vector = ricemath.sky.sun_times(2026, [6 12], 21, 1, 69.65, 18.96);
    assert(vector.kind, [1 2]);
end

%!test
%! test_sun_times();
