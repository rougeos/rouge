//! `kit-system holders FOLDER…`: who of this person holds what is beneath those folders (rouge-who,
//! T113), as one line of JSON, and the end. The folders are where a disk's volumes are open. It is run
//! once for each question of the desktop's dialog (T111; @rouge-kit/system/disk-holders), and its
//! answer goes to no app (D173).
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use rouge_who::{look, Holder, Limit, Target, Who};
use serde_json::{json, Value};

/// The person waits for the dialog.
const WITHIN: Duration = Duration::from_secs(1);

pub fn run(folders: &[PathBuf]) -> ExitCode {
    let answer = look(&Target::Folders(folders), WITHIN);
    let mut line = json!({ "holders": answer.holders.into_iter().map(told).collect::<Vec<_>>() });
    if let Some(limit) = answer.not_whole {
        line["not_whole"] = match limit {
            Limit::Time => "time",
            Limit::Processes => "processes",
            Limit::Descriptors => "descriptors",
            Limit::Documents => "documents",
            Limit::Failed => "failed",
        }
        .into();
    }
    crate::lines::send(&line);
    ExitCode::SUCCESS
}

fn told(holder: Holder) -> Value {
    let mut told = match holder.who {
        Who::App { id, environment } => {
            let mut app = json!({ "app": id });
            if let Some(environment) = environment {
                app["environment"] = environment.into();
            }
            app
        }
        Who::Environment { id } => json!({ "environment": id }),
        Who::Program { name } => json!({ "program": name }),
        Who::NotKnown => json!({ "not_known": true }),
    };
    told["writes"] = holder.writes.into();
    told["units"] = holder.units.into();
    told
}
