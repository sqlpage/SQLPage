use std::borrow::Cow;
use std::io::ErrorKind;

use tracing::Instrument;

use crate::diagnostic::Diagnostic;
use crate::webserver::http_request_info::RequestInfo;

/// Executes an external command and returns its output.
pub(super) async fn exec<'a>(
    request: &'a RequestInfo,
    program_name: Cow<'a, str>,
    args: Vec<Cow<'a, str>>,
) -> anyhow::Result<String> {
    if !request.app_state.config.allow_exec {
        return Err(Diagnostic::new("The sqlpage.exec() function is disabled")
            .hint("Use allow_exec to enable trusted commands. Keep the executable name under your control.")
            .into());
    }
    let exec_span = tracing::info_span!(
        "subprocess",
        otel.name = format!("EXEC {program_name}"),
        process.command = %program_name,
        process.args_count = args.len(),
    );
    let res = tokio::process::Command::new(&*program_name)
        .args(args.iter().map(|x| &**x))
        .output()
        .instrument(exec_span)
        .await
        .map_err(|error| {
            let diagnostic = match error.kind() {
                ErrorKind::NotFound => Diagnostic::new(format!(
                    "Missing executable or interpreter for {program_name:?}"
                ))
                .hint("Check the executable path and any interpreter path it declares."),
                ErrorKind::PermissionDenied => Diagnostic::new(format!(
                    "Permission denied starting command {program_name:?}"
                )),
                _ => Diagnostic::new(format!("Could not start command {program_name:?}")),
            };
            anyhow::Error::new(error).context(diagnostic)
        })?;
    if !res.status.success() {
        return Err(
            Diagnostic::new(format!("Command {program_name:?} failed ({})", res.status))
                .detail("Standard error", String::from_utf8_lossy(&res.stderr))
                .into(),
        );
    }
    Ok(String::from_utf8_lossy(&res.stdout).into_owned())
}
