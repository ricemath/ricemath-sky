Feature: Python scalar functions accept measured arguments

  Scenario: Python plain compatibility
    Given plain arguments for every scoped Python function
    When the calls execute
    Then signatures, return types and results keep the existing contract and no uncertainty attribute is read

  Scenario: Python mixed measured arguments
    Given the offline measured test class in each argument position mixed with plain numbers
    When each scoped Python function runs under its existing name
    Then the nominal bits and standard deviations match tests/data/uncertain_reference.tsv

  Scenario: Python correlations survive calls
    Given shared and correlated measured inputs
    When two calls using the same input are subtracted
    Then the uncertainty follows the combined derivative and covariance reaches C as correlations

  Scenario: Python exact and invalid inputs
    Given exact inputs, invalid standard deviations and nominal domain failures
    When Python functions run
    Then exact inputs stay exact and the binding error classes name std_dev or the input

  Scenario: Python limit and corner warnings
    Given an input near a limit
    When the Python function runs
    Then NearLimitWarning names the affected input

  Scenario: Python unavailable outputs
    Given a jump case
    When the Python function runs
    Then the binding error is raised with output context

  Scenario: Python stubs and array boundary
    Given the generated Python stubs
    When signatures are inspected
    Then the plain signature precedes the uncertain overload

  Scenario: Python repository checks
    Given the Python implementation
    When the tests and tools/gate.sh run offline
    Then all checks pass
