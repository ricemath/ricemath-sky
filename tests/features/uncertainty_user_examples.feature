Feature: User pages show the plain call first, then uncertainty

  Scenario: Plain-first uncertainty examples
    Given each required documentation file for a present language
    When its section order is checked
    Then the plain call comes first and the uncertainty section follows with the sentence that plain calls do not change

  Scenario: Acceptance test conventions
    Given the test modules of this change
    When they run
    Then each finishes under one minute

  Scenario: Final repository gate
    Given the completed head
    When tools/gate.sh runs offline
    Then it ends with GATE GREEN
