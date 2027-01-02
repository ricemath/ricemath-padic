Feature: Private wide arithmetic of the Blood port

  Scenario: Carry and borrow across words
    Given the wide operations required by src/roots.rs and src/logexp.rs
    When blood/padic/wide_tests.blood exercises carry and borrow across the two words
    Then the resulting words match the expected values and the type stays private

  Scenario: Wide arithmetic boundaries
    Given the largest supported operands and division boundary cases
    When blood/padic/wide_tests.blood runs
    Then the operations give the expected quotient and remainder without overflow traps

  Scenario: Native wide arithmetic tests
    Given the package and its importers
    When the Blood step runs its tests
    Then all new tests run and pass and no native library dependency is introduced

  Scenario: Wide arithmetic guardrails
    Given the completed change
    When its tests and scope are checked
    Then every new test takes under one minute and no Petri net place or transition changes
