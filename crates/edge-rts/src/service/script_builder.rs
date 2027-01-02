use edge_core::domain::{OnDeath, OnHeight, RadScript, RadScriptAction, RadScriptState};
use edge_parse::domain::{SourceProblem, read_condition};

use crate::service::action_reader::read_action;
use crate::service::command::Command;

/// A script which is not complete yet.
pub struct ScriptBuilder {
    script: RadScript,
    // Pending state info for current script
    pending_wait_tics: i32,
    pending_label: Option<String>,
}

impl ScriptBuilder {
    /// RadiusTrigger <x> <y> <radius>
    /// RadiusTrigger <x> <y> <radius> <low z> <high z>
    ///
    /// RectTrigger <x1> <y1> <x2> <y2>
    /// RectTrigger <x1> <y1> <x2> <y2> <z1> <z2>
    ///
    /// -AJA- 1999/09/12: Reworked for having Z-restricted triggers.
    pub fn new(command: &Command) -> Result<ScriptBuilder, SourceProblem> {
        let is_rect = command.name == "RECT_TRIGGER";
        // The height is after these.
        let count = if is_rect { 4 } else { 3 };
        let pars = command.parameters;
        // only one of the two heights
        if pars.len() == count + 1 {
            let message = format!("{}: Wrong number of parameters.", command.written);
            return Err(command.problem(message));
        }

        let mut script = RadScript::new();
        let check_range = |what: &str, low: f32, high: f32, is_bad: bool| {
            if is_bad {
                let written = command.written;
                command.tolerate(format!("{written}: bad {what} range {low:.1} to {high:.1}"))?;
            }
            Ok(())
        };
        if is_rect {
            let (x1, y1) = (command.float(&pars[0])?, command.float(&pars[1])?);
            let (x2, y2) = (command.float(&pars[2])?, command.float(&pars[3])?);
            check_range("X", x1, x2, x1 > x2)?;
            check_range("Y", y1, y2, y1 > y2)?;
            script.x = (x1 + x2) / 2.0;
            script.y = (y1 + y2) / 2.0;
            script.radius_x = (x1 - x2).abs() / 2.0;
            script.radius_y = (y1 - y2).abs() / 2.0;
        } else {
            script.x = command.float(&pars[0])?;
            script.y = command.float(&pars[1])?;
            script.radius_x = command.float(&pars[2])?;
            script.radius_y = script.radius_x;
        }

        if let Some([z1, z2]) = pars.get(count..count + 2) {
            let (z1, z2) = (command.float(z1)?, command.float(z2)?);
            // A rectangle can be wrong by 1.
            let limit = if is_rect { z2 + 1.0 } else { z2 };
            check_range("height", z1, z2, z1 > limit)?;
            script.z = (z1 + z2) / 2.0;
            script.radius_z = Some((z1 - z2).abs() / 2.0);
        }
        Ok(ScriptBuilder { script, pending_wait_tics: 0, pending_label: None })
    }

    /// `RAD_ParseEndRadiusTrigger`
    pub fn finish(mut self) -> RadScript {
        // handle any pending WAIT or LABEL values
        if self.pending_wait_tics > 0 || self.pending_label.is_some() {
            self.add_state(None);
        }
        self.script
    }

    /// Adds a new action state to the tail of the current set of states
    /// for the given radius trigger (`AddStateToScript`).
    fn add_state(&mut self, action: Option<RadScriptAction>) {
        self.script.states.push(RadScriptState {
            tics: std::mem::take(&mut self.pending_wait_tics),
            action,
            label: self.pending_label.take(),
        });
    }

    /// Deals with a command inside a script.
    pub fn run(&mut self, command: &Command) -> Result<(), SourceProblem> {
        if self.set_property(command)? {
            return Ok(());
        }
        let pars = command.parameters;
        match command.name {
            // Label <label>
            "LABEL" => {
                if let Some(label) = &self.pending_label {
                    let message = format!("State already has a label: '{label}'");
                    return Err(command.problem(message));
                }
                // handle any pending WAIT value
                if self.pending_wait_tics > 0 {
                    self.add_state(None);
                }
                self.pending_label = Some(pars[0].clone());
            }
            // Wait <time>
            "WAIT" => {
                let tics = command.time(&pars[0], 0)?;
                if tics <= 0 {
                    let message = format!("{}: Invalid time: {tics}", command.written);
                    return Err(command.problem(message));
                }
                self.pending_wait_tics = self.pending_wait_tics.wrapping_add(tics);
            }
            _ => {
                let action = read_action(command, &self.script)?;
                self.add_state(Some(action));
            }
        }
        Ok(())
    }

    /// Returns false if the command is not a property.
    fn set_property(&mut self, command: &Command) -> Result<bool, SourceProblem> {
        let pars = command.parameters;
        let written = command.written;
        let script = &mut self.script;
        match command.name {
            // Name <name>
            "NAME" => {
                if let Some(name) = &script.name {
                    let message = format!("Script already has a name: '{name}'");
                    return Err(command.problem(message));
                }
                script.name = Some(pars[0].clone());
            }
            // Tag <number>
            "TAG" => {
                if script.tag != 0 {
                    let message = format!("Script already has a tag: '{}'", script.tag);
                    return Err(command.problem(message));
                }
                script.tag = command.integer(&pars[0])?;
            }
            // When_Appear 1:2:3:4:5:SP:COOP:DM
            "WHEN_APPEAR" => script.appear = command.when_appear(&pars[0])?,
            // When_Player_Num <min> [max]
            "WHEN_PLAYER_NUM" => {
                let min = command.integer(&pars[0])?;
                let max = command.get(1).map(|text| command.integer(text)).transpose()?;
                let max = max.unwrap_or(RadScript::MAX_PLAYERS);
                if min < 0 || min > max {
                    let message = format!("{written}: Illegal range: {min}..{max}");
                    return Err(command.problem(message));
                }
                (script.min_players, script.max_players) = (min, max);
            }
            // Net_Mode SEPARATE
            // Net_Mode ABSOLUTE
            //
            // NOTE: IGNORED FOR BACKWARDS COMPATIBILITY
            "NET_MODE" => {}
            // Tagged_Repeatable
            // Tagged_Repeatable <num repetitions>
            // Tagged_Repeatable <num repetitions> <delay>
            "TAGGED_REPEATABLE" => {
                if script.repeat_count.is_some() {
                    return Err(command.problem(format!("{written}: can only be used once.")));
                }
                let count = command.get(0).map_or(Ok(0), |text| command.integer(text))?;
                // As in C++, a negative number is the same as none.
                script.repeat_count = (count >= 0).then_some(count);
                // -ES- 2000/03/03 Changed to RAD_CheckForTime.
                script.repeat_delay = match command.get(1) {
                    Some(text) => command.time(text, script.repeat_delay)?,
                    None => 1,
                };
            }
            "TAGGED_USE" => script.tagged_use = true,
            "TAGGED_INDEPENDENT" => script.tagged_independent = true,
            "TAGGED_IMMEDIATE" => script.tagged_immediate = true,
            // NOTE: IGNORED FOR BACKWARDS COMPATIBILITY
            "TAGGED_PLAYER_SPECIFIC" => {}
            "TAGGED_DISABLED" => script.tagged_disabled = true,
            // Tagged_Path  <next node>
            "TAGGED_PATH" => script.next_in_path.insert(0, pars[0].clone()),
            // Path_Event  <label>
            "PATH_EVENT" => {
                if script.path_event.is_some() {
                    let message = format!("{written}: Can only be used once per trigger.");
                    return Err(command.problem(message));
                }
                script.path_event = Some(command.label(&pars[0])?);
            }
            // OnDeath <thing type>
            // OnDeath <thing type> <threshhold>
            "ONDEATH" => {
                let thing = command.thing(&pars[0])?;
                let threshold = command.get(1).map_or(Ok(0), |text| command.integer(text))?;
                script.on_death.push(OnDeath { thing, threshold });
            }
            // OnHeight <low Z> <high Z>
            // OnHeight <low Z> <high Z> <sector num>
            //
            // OnCeilingHeight <low Z> <high Z>
            // OnCeilingHeight <low Z> <high Z> <sector num>
            "ONHEIGHT" | "ONCEILINGHEIGHT" => {
                let (low, high) = (command.float(&pars[0])?, command.float(&pars[1])?);
                if low > high {
                    let message = format!("{written}: bad height range {low:.1}..{high:.1}");
                    return Err(command.problem(message));
                }
                // get sector reference
                let sector = command.get(2).map_or(Ok(-1), |text| command.integer(text))?;
                let is_ceiling = command.name == "ONCEILINGHEIGHT";
                script.on_height.push(OnHeight { is_ceiling, low, high, sector });
            }
            // OnCondition  <condition>
            "ONCONDITION" => {
                let weapons = &command.definitions.weapons;
                let tolerate = |message| command.tolerate(message);
                script.conditions.extend(read_condition(&pars[0], weapons, &tolerate)?);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
