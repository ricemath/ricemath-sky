Feature: MATLAB uncertain measurement structs
  Proved by matlab/tests/test_uncertain.m, matlab/tests/test_docs.m, tests/uncertain_reference.rs and tools/gate.sh (no pytest in this project).

  Scenario: Plain MATLAB compatibility
    Given the plain MATLAB functions
    When each runs with numbers
    Then the result is unchanged and no struct is inspected

  Scenario: MATLAB reference results
    Given tests/data/uncertain_reference.tsv
    When the MATLAB names receive scalar measurement structs
    Then nominal bits equal plain results and the gradient matches the reference

  Scenario: MATLAB variance and correlations
    Given independent measurements and a correlated example
    When variance is calculated from the returned gradient
    Then it equals the sum of g[i] g[j] u[i] u[j] r[i][j]

  Scenario: MATLAB invalid inputs
    Given a struct array or a bad std_dev
    When the function runs
    Then the error names the reason and std_dev

  Scenario: MATLAB limits and corners
    Given an input near a limit
    When the function runs
    Then the near_limit warning is issued and the full result is kept

  Scenario: MATLAB jumps
    Given a seam within two standard deviations
    When the function runs
    Then affected outputs are NaN with a reason in unavailable

  Scenario: MATLAB user page
    Given docs/matlab.md
    When tools/check_pages.py runs
    Then the plain example comes first and the measured section follows

  Scenario: Complete binding gate
    Given the MATLAB changes
    When tools/gate.sh runs
    Then it ends with GATE GREEN
