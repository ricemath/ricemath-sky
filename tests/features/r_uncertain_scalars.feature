Feature: R scalar functions accept uncertain arguments

  Scenario: R plain compatibility
    Given plain arguments for every scoped R function
    When the functions run
    Then signatures, errors, return types and result bits keep the existing contract

  Scenario: R measured and exact inputs
    Given an offline S3 uncertain class with mixed measured and plain arguments
    When the scoped R functions run
    Then caller operators build each field with the reference uncertainty and exact inputs give zero std_dev

  Scenario: R correlations survive calls
    Given shared and correlated uncertain inputs
    When two calls sharing an input are subtracted
    Then the uncertainty follows the combined derivative

  Scenario: R errors and warning conditions
    Given invalid standard deviations and input limits
    When R functions run
    Then errors keep the binding class and near_limit warnings name the input

  Scenario: R unavailable outputs and array boundary
    Given jump cases and uncertain batch samples
    When R functions run
    Then unavailable fields are NA with reasons and arrays fail clearly
