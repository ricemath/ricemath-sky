Feature: Perl uncertain measurement records
  Proved by perl/t/06-uncertain.t, perl/t/20-docs.t and tools/gate.sh (no pytest in this project).

  Scenario: Plain Perl compatibility
    Given the plain Perl functions
    When each runs with numbers
    Then the result is unchanged and no record is inspected

  Scenario: Perl reference results
    Given tests/data/uncertain_reference.tsv
    When the Perl names receive measurement records
    Then nominal bits equal plain results and the gradient matches the reference

  Scenario: Perl variance and correlations
    Given independent measurements
    When variance is calculated from the returned gradient
    Then it equals the sum of g[i] g[j] u[i] u[j] r[i][j]

  Scenario: Perl invalid inputs
    Given an Uncertain object or a bad std_dev
    When the function runs
    Then the error names the reason

  Scenario: Perl limits and corners
    Given an input near a limit
    When the function runs
    Then carp emits near_limit and the full result is kept

  Scenario: Perl jumps
    Given a seam within two standard deviations
    When the function runs
    Then affected outputs are undef with a reason in unavailable

  Scenario: Perl user page
    Given docs/perl.md
    When tools/check_pages.py runs
    Then the plain example comes first and the measured section follows

  Scenario: Perl gate
    Given the Perl changes
    When tools/gate.sh runs offline
    Then the gate ends with GATE GREEN
