# Trace of the criteria of SKY-X04-CONSTELLATION-LOOKUP-MLXL-2. This project has no pytest: each
# scenario is proved by the Octave test or the command named in its last line.
Feature: Constellation lookup in MATLAB/Octave

  Scenario: MATLAB replays constellation lookup fixtures
    Given the oracle fixtures for constellation_at and constellation_at_b1875
    When the Octave replay test runs
    Then both functions are callable from MATLAB/Octave and their results match the fixture rows, which the Rust tests replay bit for bit
    # proof: matlab/tests/test_constellations.m (run by tools/gate.sh through matlab/tests/run_tests.m)

  Scenario: Generator binds both functions
    Given tools/matlab/gen_mex.py
    When it runs with --check
    Then neither function is in NOT_IN_MATLAB and matlab/generated/ matches the generator output
    # proof: python3 -I tools/matlab/gen_mex.py --check

  Scenario: MATLAB returns the C error status
    Given a fixture row that expects a C error
    When the MATLAB wrapper runs
    Then it returns [result, err] with the C status and detail of that row
    # proof: matlab/tests/test_constellations.m check_row (status, kind_name, field, message; one-output form throws)

  Scenario: Gate is green after MATLAB bindings
    Given the head
    When tools/gate.sh runs
    Then its last line is GATE GREEN, the new tests run in less than 1 minute, and the Petri net is unchanged
    # proof: tools/gate.sh
