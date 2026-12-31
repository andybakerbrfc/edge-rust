//! Unit tests for `src/service/command_table.rs`.

use crate::common::{error, trigger};

#[test]
fn names_can_be_written_in_several_ways() {
    let commands = trigger("TipSetPos 1 2\ntip_set_pos 1 2").commands;
    assert!(commands.iter().all(|command| command.name == "TIP_SET_POS"));
}

#[test]
fn commands_outside_a_trigger_are_refused() {
    assert_eq!(
        error("Wait 1"),
        "RTS command 'Wait' used in wrong place (found in outer area, should be in trigger area)."
    );
    assert_eq!(
        error("START_MAP A\n#CLEARALL"),
        "RTS command '#CLEARALL' used in wrong place (found in map area, should be in outer area)."
    );
}
