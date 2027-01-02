function test_batch()
    % TEST_BATCH Batch against scalar calls: bits for lengths 0, 1, 64, 65; one invalid.
    % Copyright (c) 2026 Kevin J. Rice
    names = {'mean_obliquity', 'greenwich_mean_sidereal_time', 'illuminated_fraction', ...
             'tt_from_ut1', 'ut1_from_tt'};
    for k = 1:numel(names)
        check_lengths(names{k});
        check_invalid(names{k});
    end
end

function result = inputs(name, count)
    % INPUTS Valid first and second input columns of one length.
    start = 2451545;
    if strcmp(name, 'illuminated_fraction')
        start = 0.5;
    end
    result = {start + 0.01 * (1:count), 69 + 0.001 * (1:count)};
end

function call = arguments(name, data)
    % ARGUMENTS The inputs that the call takes: one array or two.
    call = data(1);
    if any(strcmp(name, {'tt_from_ut1', 'ut1_from_tt'}))
        call = data(1:2);
    end
end

function check_lengths(name)
    % CHECK_LENGTHS Given valid inputs, each batch element has the bits of the scalar call.
    batch = str2func(['ricemath.sky.' name '_batch']);
    scalar = str2func(['ricemath.sky.' name]);
    for count = [0 1 64 65]
        data = inputs(name, count);
        args = arguments(name, data);
        [out, err] = batch(args{:});
        assert(isempty(err));
        assert(numel(out), count);
        for i = 1:count
            one = cellfun(@(x) x(i), args, 'UniformOutput', false);
            assert(typecast(out(i), 'uint64') == typecast(scalar(one{:}), 'uint64'));
        end
    end
end

function check_invalid(name)
    % CHECK_INVALID Given one invalid element, it is NaN and err names it.
    batch = str2func(['ricemath.sky.' name '_batch']);
    scalar = str2func(['ricemath.sky.' name]);
    data = inputs(name, 5);
    data{1}(4) = Inf;
    args = arguments(name, data);
    [out, err] = batch(args{:});
    assert(isnan(out(4)));
    assert(~isempty(err) && double(err.index) == 3);
    assert(strcmp(err.kind_name, 'invalid_input'));
    for i = [1 2 3 5]
        one = cellfun(@(x) x(i), args, 'UniformOutput', false);
        assert(typecast(out(i), 'uint64') == typecast(scalar(one{:}), 'uint64'));
    end
    caught = false;
    try
        batch(args{:});
    catch
        caught = true;
    end
    assert(caught);
end

%!test
%! test_batch();
