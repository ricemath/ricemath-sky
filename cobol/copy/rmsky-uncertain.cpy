      *> Items of the -U calls (numbers with an uncertainty). Optional: the plain calls do not use it.
      *> Every -U program takes: the plain integer inputs (if any), then these items.
      *> Values and standard deviations are in the order of the plain call.
      *> Output k, input i: gradient is rmsky-u-out-grad((k - 1) * inputs + i).
      *> Status is 0 for a result, also with a note. A note is empty, "near_limit: <input>" or
      *> "unavailable: <reason>". After an error, rmsky-u-error names the reason (and std_dev for a
      *> bad standard deviation).
       01  rmsky-u-values.
           05  rmsky-u-value usage comp-2 occurs 6.
       01  rmsky-u-stds.
           05  rmsky-u-std usage comp-2 occurs 6.
       01  rmsky-u-out-values.
           05  rmsky-u-out-value usage comp-2 occurs 7.
       01  rmsky-u-out-stds.
           05  rmsky-u-out-std usage comp-2 occurs 7.
       01  rmsky-u-out-grad.
           05  rmsky-u-grad usage comp-2 occurs 42.
       01  rmsky-u-notes.
           05  rmsky-u-note pic x(80) occurs 7.
       01  rmsky-u-status usage binary-long signed.
       01  rmsky-u-error pic x(180).
