//! Game preparation without a window. Imperio draws the panel; this side runs the
//! same steps as the setup page and prints one JSON object per line.
use super::{
    native_setup_view::{CapabilityLevel, SetupStageKind, ShaderSetupMode, SourceFolderStatus},
    *,
};
use serde_json::{Value, json};
use std::{
    io::{BufRead, Write},
    sync::atomic::AtomicBool,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub game: Option<PathBuf>,
    /// Only report what is ready, without changing anything.
    pub check: bool,
    /// `Some(true)` prepares the shaders before play, `None` keeps the saved choice.
    pub shaders: Option<bool>,
}

pub fn parse(args: &[&str]) -> Result<Request> {
    let mut request = Request::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "--check" => request.check = true,
            "--game" => {
                let dir = PathBuf::from(args.next().context("expected a folder after --game")?);
                ensure!(dir.is_absolute(), "--game needs a full path");
                request.game = Some(dir);
            }
            "--shaders" => {
                request.shaders = Some(match args.next().copied() {
                    Some("now") => true,
                    Some("play") => false,
                    _ => bail!("expected now or play after --shaders"),
                })
            }
            other => bail!("unexpected argument '{other}' after --prepare"),
        }
    }
    Ok(request)
}

pub fn run(root: &Path, request: Request) -> Result<()> {
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    // A "cancel" line, or Imperio closing its end, stops the work. Finished parts are kept.
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            if line.is_ok_and(|line| line.trim() == "cancel") {
                break;
            }
        }
        stop.store(true, Ordering::Relaxed);
    });
    let mut app = AppState::open(root, core::state_dir()?.join("art"), false)?;
    drive(&mut app, &request, &cancel, &mut |event| {
        let mut out = std::io::stdout().lock();
        writeln!(out, "{event}")?;
        out.flush()?;
        Ok(())
    })
}

pub(super) fn drive(
    app: &mut AppState,
    request: &Request,
    cancel: &AtomicBool,
    say: &mut dyn FnMut(Value) -> Result<()>,
) -> Result<()> {
    ensure!(
        app.native_backend.is_some(),
        "This folder does not have the engine setup tools"
    );
    match &request.game {
        Some(game) => app.choose_native_source(game.clone())?,
        None if !app.native_polling() => app.start_native_scan()?,
        None => {}
    }
    let (mut core, mut textures, mut stopping, mut chosen) = (false, false, false, false);
    let mut last = Value::Null;
    loop {
        if cancel.load(Ordering::Relaxed) {
            stopping = true;
            app.cancel_native_worker();
        }
        app.poll_native_setup();
        let now = state(app);
        if now != last {
            say(now.clone())?;
            last = now;
        }
        if app.native_busy() || app.native_polling() {
            std::thread::sleep(Duration::from_millis(60));
            continue;
        }
        if stopping || request.check {
            break;
        }
        let setup = &mut app.native_setup;
        if !chosen {
            chosen = true;
            if let Some(now) = request.shaders
                && (setup.shader_baker_available || !now)
            {
                let mode = if now {
                    ShaderSetupMode::LocalBaker
                } else {
                    ShaderSetupMode::RuntimeCompiler
                };
                if mode != setup.shader_mode {
                    setup.shader_mode = mode;
                    if setup.ready_to_play {
                        core = true;
                        app.native_setup_intent(SetupUiAction::StartSetup)?;
                        continue;
                    }
                }
            }
        }
        // Every step runs once, so a step that keeps failing is reported instead of repeated.
        match app.native_setup.primary_action() {
            Some(
                action @ (SetupUiAction::StartSetup
                | SetupUiAction::ResumeSetup
                | SetupUiAction::RetrySetup),
            ) if !core && app.native_setup.can_start_or_resume() => {
                core = true;
                app.native_setup_intent(action)?;
            }
            Some(SetupUiAction::BakeTextures) if !textures => {
                textures = true;
                app.native_setup_intent(SetupUiAction::BakeTextures)?;
            }
            _ => break,
        }
    }
    say(json!({
        "event": "end",
        "ready": app.native_setup.ready_to_play,
        "canceled": stopping,
        "error": app.native_setup.error_message(),
    }))
}

fn state(app: &AppState) -> Value {
    let setup = &app.native_setup;
    let stages: serde_json::Map<String, Value> = setup
        .stages
        .iter()
        .map(|row| {
            let name = match row.kind {
                SetupStageKind::ConvertExecutable => "game",
                SetupStageKind::LocalShaderSetup => "shaders",
                SetupStageKind::BakeTexturePacks => "textures",
                SetupStageKind::VerifyPacks => "check",
            };
            let (status, done, total) = match &row.status {
                SetupStageStatus::Pending => ("pending", 0, 0),
                SetupStageStatus::Resumable { done, total } => ("paused", *done, *total),
                SetupStageStatus::Running { done, total, .. } => ("running", *done, *total),
                SetupStageStatus::Done { .. } => ("done", 0, 0),
                SetupStageStatus::Skipped { .. } => ("skipped", 0, 0),
                SetupStageStatus::Failed { .. } => ("failed", 0, 0),
            };
            (
                name.into(),
                json!({"status": status, "done": done, "total": total}),
            )
        })
        .collect();
    let (source, missing) = match &setup.source_status {
        SourceFolderStatus::Unselected => ("unselected", vec![]),
        SourceFolderStatus::Ready => ("ready", vec![]),
        SourceFolderStatus::MissingRequiredFiles(files) => ("missing", files.clone()),
        SourceFolderStatus::Moved { .. } => ("moved", vec![]),
        SourceFolderStatus::InstallInsideSource { .. } => ("inside", vec![]),
    };
    let checks: Vec<Value> = setup
        .capabilities
        .iter()
        .map(|badge| {
            json!({
                "id": badge.id,
                "level": match badge.level {
                    CapabilityLevel::Checking => "checking",
                    CapabilityLevel::Ready => "ready",
                    CapabilityLevel::Advisory => "advisory",
                    CapabilityLevel::Required => "required",
                },
                "detail": badge.remediation,
            })
        })
        .collect();
    json!({
        "event": "state",
        "checking": setup.scanning,
        "running": setup.running,
        "ready": setup.ready_to_play,
        "core": setup.core_ready,
        "source": source,
        "folder": setup.source_dir,
        "missing": missing,
        "stages": stages,
        "packs": setup.texture_packs_done,
        "packs_total": setup.texture_packs_total,
        "shaders": if setup.shader_mode == ShaderSetupMode::LocalBaker { "now" } else { "play" },
        "shader_tool": setup.shader_baker_available,
        "free": (!setup.space_unknown).then_some(setup.available_bytes),
        "needed": setup.needed_bytes,
        "checks": checks,
        "message": setup.current_item,
        "error": setup.error_message(),
    })
}

/// Says why the preparation could not start, in the same format.
pub fn refuse(error: &str) {
    println!(
        "{}",
        json!({"event": "end", "ready": false, "canceled": false, "error": error})
    );
}
