use edge_core::domain::{Damage, LabelOffset};
use edge_parse::domain::SourceProblem;

use crate::service::entry_target::match_field;
use crate::service::state_reader::label_offset;
use crate::service::value_reader::ValueReader;

/// The fields of a group like `DAMAGE` or `EXPLODE_DAMAGE` (`damage_commands`).
pub fn set_damage(
    damage: &mut Damage,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "VAL" => damage.nominal = reader.float(value)?,
        "MAX" => damage.linear_max = reader.float(value)?,
        "ERROR" => damage.error = reader.float(value)?,
        "DELAY" => reader.read_time(value, &mut damage.delay)?,
        "OBITUARY" => damage.obituary = value.to_owned(),
        "PAIN_STATE" => damage.pain = Some(read_label(value, reader)?),
        "DEATH_STATE" => damage.death = Some(read_label(value, reader)?),
        "OVERKILL_STATE" => damage.overkill = Some(read_label(value, reader)?),
    })
}

/// `DDF_AtkGetLabel`
fn read_label(text: &str, reader: &ValueReader) -> Result<LabelOffset, SourceProblem> {
    // check for `:' in string
    if text.is_empty() || text.starts_with(':') {
        return Err(reader.problem(format!("Bad State `{text}'.")));
    }
    Ok(label_offset(text))
}
