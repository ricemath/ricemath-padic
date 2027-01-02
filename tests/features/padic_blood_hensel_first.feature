Feature: First three Hensel functions of the Blood port

  Scenario: First three declarations
    Given public declarations 1 through 3 of src/hensel.rs
    When blood/padic/hensel.blood is compared with the module
    Then roots_mod_p, hensel_lift and hensel_lift_general keep their names, argument order, errors and check order

  Scenario: First group native cases
    Given the first group of ported functions
    When the Blood step runs blood test
    Then every case of blood/padic/hensel_tests.blood runs and passes without a skipped or refused test

  Scenario: First group comparison table
    Given the exact.tsv inputs, error cases and edge values
    When examples/blood_table.rs emits its table
    Then each of the three functions has at least three lines and no file is read

  Scenario: First group replay integrity
    Given the generated table
    When blood/check replays it
    Then every result matches the Rust text and a missing, unknown or wrong line fails

  Scenario: First group guardrails
    Given the completed first group
    When the linkage, duration and Petri checks run
    Then no foreign linkage is added, each new test takes under one minute and the Petri net is unchanged
