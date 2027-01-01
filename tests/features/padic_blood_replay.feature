Feature: Blood replay of the Rust reference table

  Scenario: Complete Rust reference table
    Given the Rust example examples/blood_table.rs
    When cargo runs it offline with the locked dependencies
    Then it computes results from Rust without reading a file or embedding expected results
    And it emits at least three cases per ported function and each error value with its reason

  Scenario: Exact table encoding
    Given integer, list and error cases
    When the example serializes them and Blood reads them
    Then integers use decimal, lists use commas and errors keep their names and reason texts

  Scenario: Exact native replay
    Given a freshly generated reference table
    When check.main replays it
    Then every ported function agrees and the output reports the compared line count

  Scenario: Corrupt table rejected
    Given a table with one line removed, one line repeated or one changed bit
    When check.main replays each variant
    Then each run exits unsuccessfully and ends with a line starting ERROR: the Blood functions and the table

  Scenario: Invalid function coverage rejected
    Given a table naming an unknown function or containing no line for a ported function
    When check.main replays it
    Then it exits unsuccessfully and ends with a line starting ERROR: the Blood functions and the table

  Scenario: Replay change guardrails
    Given the replay implementation
    When the scope checks run
    Then no Blood source has foreign linkage and the Petri net is unchanged
