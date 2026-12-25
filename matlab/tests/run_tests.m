function failures = run_tests()
    % RUN_TESTS Run every Octave test file and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        path = fullfile(files(index).folder, files(index).name);
        [passed, total] = test(path, 'quiet');
        if passed < total
            printf('FAILED %s: %d of %d tests passed\n', files(index).name, passed, total);
            test(path, 'verbose');
        end
        failures = failures + total - passed + (total == 0);
    end
end
