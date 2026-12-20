# Trace of the criteria of SKY-X04-CONSTELLATION-LOOKUP-MLXL-1. This project has no pytest: each
# scenario is proved by the Rust test or the command named in its last line.
Feature: Constellation lookup fixtures

  Scenario: Oracle fixtures exist for both built functions
    Given the spec file spec/constellations.yaml
    When python3 -I tools/oracle/gen_constellations.py and tools/check_specs.py run
    Then rows exist for constellation_at and constellation_at_b1875, MANIFEST holds their sha lines, and the checker accepts the module
    # proof: tests/constellations.rs fixture_rows_replay_for_both_functions; tools/check_specs.py; tools/check_fixtures.py

  Scenario: Generator passes a boundary row array
    Given a function with a pointer to const rows followed by a size_t count
    When python3 -I tools/gen_capi.py runs
    Then the header declares the call with the row array and its length in a constellations section
    # proof: python3 -I tools/gen_capi.py --check; capi/tests/constellations.rs

  Scenario: Fixtures cover edge cases
    Given the fixture rows
    When the fixture tests run
    Then they include an empty table, a point on a boundary, points near each pole and B1875 precession inputs
    # proof: tests/constellations.rs fixture_covers_edge_cases

  Scenario: Fixture sources have a clear licence
    Given the spec file and PROVENANCE.md
    Then both say the rows are made up, Delporte 1930 and Roman 1987 are read: none, and no GPL or CeCILL source is named
    # proof: tests/constellations.rs sources_state_made_up_rows_and_clear_licence

  Scenario: Gate is green after fixtures
    Given the head
    When tools/gate.sh runs
    Then its last line is GATE GREEN
