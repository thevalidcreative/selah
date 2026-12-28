//! Display manager.
//!
//! Isolates multi-monitor logic: discovering monitors, deciding what each one
//! shows, and opening, moving and closing the windows on them. Nothing here
//! knows about Bible content or live audio.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Monitor};

use crate::errors::AppError;
use crate::events::{self, PresentationDisplayEvent};
use crate::models::settings::{PresentationSettings, ScreenKind};

/// A monitor available to the operating system.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    pub index: usize,
    pub name: Option<String>,
    pub size: (u32, u32),
    pub position: (i32, i32),
    pub scale_factor: f64,
    pub is_primary: bool,
}

/// What a window on one of the screens is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// The congregation's screen; sound comes from here.
    Main,
    Extra(ScreenKind),
}

impl Role {
    /// Start of the window label. The rest is the display it is on, so a screen
    /// that gets another job gets another window.
    fn prefix(self) -> &'static str {
        match self {
            Role::Main => "presentation-",
            Role::Extra(ScreenKind::Congregation) => "copy-",
            Role::Extra(ScreenKind::Stage) => "stage-",
            Role::Extra(ScreenKind::LowerThirds) => "lower-",
        }
    }

    fn page(self) -> &'static str {
        match self {
            Role::Main => "presentation.html",
            Role::Extra(ScreenKind::Congregation) => "presentation.html?copy",
            Role::Extra(ScreenKind::Stage) => "web.html?view=stage",
            Role::Extra(ScreenKind::LowerThirds) => "web.html?view=lower&key=green",
        }
    }

    const ALL: [Role; 4] = [
        Role::Main,
        Role::Extra(ScreenKind::Congregation),
        Role::Extra(ScreenKind::Stage),
        Role::Extra(ScreenKind::LowerThirds),
    ];
}

/// Which displays get a window, and what for. The congregation comes first.
///
/// A saved display that is not connected is passed over, except that the
/// congregation then gets the best screen there is.
fn arrange(displays: &[DisplayInfo], settings: &PresentationSettings) -> Vec<(Role, DisplayInfo)> {
    let extras: Vec<_> = settings
        .extra_screens
        .iter()
        .filter_map(|extra| {
            let display = displays.iter().find(|d| d.index == extra.display)?;
            Some((Role::Extra(extra.shows), display))
        })
        .collect();
    let main = settings
        .own_screen
        .then(|| {
            // With no choice saved, prefer a screen that is not the operator's.
            let free = |d: &&DisplayInfo| !extras.iter().any(|(_, used)| used.index == d.index);
            displays
                .iter()
                .find(|d| Some(d.index) == settings.display_index)
                .or_else(|| displays.iter().filter(free).find(|d| !d.is_primary))
                .or_else(|| displays.first())
        })
        .flatten();
    main.map(|display| (Role::Main, display))
        .into_iter()
        .chain(
            extras
                .into_iter()
                .filter(|(_, d)| Some(d.index) != main.map(|m| m.index)),
        )
        .map(|(role, display)| (role, display.clone()))
        .collect()
}

pub struct DisplayManager {
    app: AppHandle,
}

impl DisplayManager {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    /// Lists monitors reported by the OS, in a stable order.
    pub fn list_displays(&self) -> Result<Vec<DisplayInfo>, AppError> {
        let monitors = self.available_monitors()?;
        let primary = self.primary_monitor_index(&monitors);
        Ok(monitors
            .into_iter()
            .enumerate()
            .map(|(index, monitor)| DisplayInfo {
                index,
                name: monitor.name().cloned(),
                size: {
                    let size = monitor.size();
                    (size.width, size.height)
                },
                position: {
                    let pos = monitor.position();
                    (pos.x, pos.y)
                },
                scale_factor: monitor.scale_factor(),
                is_primary: primary == Some(index),
            })
            .collect())
    }

    /// Every window that is on a screen for others to see.
    fn windows(&self) -> Vec<tauri::WebviewWindow> {
        self.app
            .webview_windows()
            .into_iter()
            .filter(|(label, _)| Role::ALL.iter().any(|r| label.starts_with(r.prefix())))
            .map(|(_, window)| window)
            .collect()
    }

    /// Whether the screens are on.
    pub fn is_open(&self) -> bool {
        !self.windows().is_empty()
    }

    /// Turns the screens on, or brings the ones that are on in line with the
    /// settings. Does nothing when no screen on this computer is in use.
    pub fn open(&self, settings: &PresentationSettings) -> Result<(), AppError> {
        let displays = self.list_displays()?;
        if displays.is_empty() {
            return Err(AppError::DisplayNotFound(
                "no displays available".to_string(),
            ));
        }
        let wanted: Vec<_> = arrange(&displays, settings)
            .into_iter()
            .map(|(role, display)| (format!("{}{}", role.prefix(), display.index), role, display))
            .collect();

        let windows = self.windows();
        for window in &windows {
            if wanted.iter().any(|(label, ..)| label == window.label()) {
                window.set_fullscreen(settings.fullscreen).map_err(|e| {
                    AppError::Presentation(format!("failed to fill the screen: {e}"))
                })?;
            } else {
                close(window)?;
            }
        }
        for (label, role, display) in &wanted {
            if !windows.iter().any(|window| window.label() == label) {
                self.open_window(label, *role, display, settings.fullscreen)?;
            }
        }
        self.tell(!wanted.is_empty());
        Ok(())
    }

    fn open_window(
        &self,
        label: &str,
        role: Role,
        display: &DisplayInfo,
        fullscreen: bool,
    ) -> Result<(), AppError> {
        // An opening guess, so the window appears on the chosen screen straight
        // away instead of flashing on the operator's own screen first. It is
        // corrected below.
        let scale = display.scale_factor.max(1.0);
        let opening_position = tauri::PhysicalPosition {
            x: display.position.0,
            y: display.position.1,
        }
        .to_logical::<f64>(scale);
        let opening_size = tauri::PhysicalSize {
            width: display.size.0,
            height: display.size.1,
        }
        .to_logical::<f64>(scale);

        let window = tauri::WebviewWindowBuilder::new(
            &self.app,
            label,
            tauri::WebviewUrl::App(role.page().into()),
        )
        .title("Selah Presentation")
        .decorations(false)
        .resizable(false)
        // The operator keeps the keyboard; only the main screen may take it.
        .focused(role == Role::Main)
        .position(opening_position.x, opening_position.y)
        .inner_size(opening_size.width, opening_size.height)
        .build()
        .map_err(|e| AppError::Presentation(format!("failed to open presentation window: {e}")))?;

        // Size the window from the monitor it actually landed on, then fill the
        // screen if asked.
        //
        // This is what keeps projected media whole and centred. A projector and
        // the operator's laptop normally run at different scale factors (a
        // Retina laptop and a 1080p TV, say). Setting the size *before* the
        // window exists makes it resolve with whichever scale factor it assumes,
        // and a window built twice as large as the screen gives the webview a
        // viewport far bigger than the picture: media is then drawn zoomed in,
        // cropped and away from the centre. Asking the window itself removes the
        // guess.
        self.fit_to_its_monitor(&window, display)?;

        if fullscreen {
            window
                .set_fullscreen(true)
                .map_err(|e| AppError::Presentation(format!("failed to fill the screen: {e}")))?;
        }
        Ok(())
    }

    /// Moves and sizes a window to cover the monitor it is on.
    ///
    /// The size is read from the window's own monitor and converted with that
    /// monitor's scale factor, so the webview's viewport matches the visible
    /// screen no matter how the two screens are configured.
    fn fit_to_its_monitor(
        &self,
        window: &tauri::WebviewWindow,
        fallback: &DisplayInfo,
    ) -> Result<(), AppError> {
        let monitor = window
            .current_monitor()
            .ok()
            .flatten()
            .or_else(|| window.primary_monitor().ok().flatten());

        let (position, size, scale) = match monitor {
            Some(monitor) => {
                let scale = monitor.scale_factor().max(1.0);
                let physics_position = *monitor.position();
                let physics_size = *monitor.size();
                (
                    physics_position.to_logical::<f64>(scale),
                    physics_size.to_logical::<f64>(scale),
                    scale,
                )
            }
            // No monitor reported (a headless session, or a display unplugged
            // between listing and opening): use the screen the operator chose.
            None => (
                tauri::PhysicalPosition {
                    x: fallback.position.0,
                    y: fallback.position.1,
                }
                .to_logical::<f64>(fallback.scale_factor.max(1.0)),
                tauri::PhysicalSize {
                    width: fallback.size.0,
                    height: fallback.size.1,
                }
                .to_logical::<f64>(fallback.scale_factor.max(1.0)),
                fallback.scale_factor.max(1.0),
            ),
        };

        window
            .set_size(tauri::LogicalSize::new(size.width, size.height))
            .map_err(|e| AppError::Presentation(format!("failed to size the projector: {e}")))?;
        window
            .set_position(tauri::LogicalPosition::new(position.x, position.y))
            .map_err(|e| AppError::Presentation(format!("failed to place the projector: {e}")))?;

        tracing::info!(
            screen = size.width,
            height = size.height,
            scale,
            "projector window fitted to its screen"
        );
        Ok(())
    }

    /// Turns every screen off.
    pub fn close(&self) -> Result<(), AppError> {
        let windows = self.windows();
        for window in &windows {
            close(window)?;
        }
        if !windows.is_empty() {
            self.tell(false);
        }
        Ok(())
    }

    /// Tells the operator's window whether the screens are on.
    fn tell(&self, open: bool) {
        let event = if open {
            events::PRESENTATION_DISPLAY_OPENED
        } else {
            events::PRESENTATION_DISPLAY_CLOSED
        };
        let _ = self.app.emit(event, PresentationDisplayEvent { open });
    }

    fn available_monitors(&self) -> Result<Vec<Monitor>, AppError> {
        let Some(window) = self.app.get_webview_window("main") else {
            return Err(AppError::DisplayNotFound(
                "main window is not available yet".to_string(),
            ));
        };
        window
            .available_monitors()
            .map_err(|e| AppError::DisplayNotFound(format!("cannot list monitors: {e}")))
    }

    fn primary_monitor_index(&self, monitors: &[Monitor]) -> Option<usize> {
        let primary = self
            .app
            .get_webview_window("main")
            .and_then(|w| w.primary_monitor().ok().flatten())?;
        monitors.iter().position(|m| {
            m.name() == primary.name()
                && m.position() == primary.position()
                && m.size() == primary.size()
        })
    }
}

fn close(window: &tauri::WebviewWindow) -> Result<(), AppError> {
    window
        .close()
        .map_err(|e| AppError::Presentation(format!("failed to close a screen: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::settings::ExtraScreen;

    fn displays(count: usize) -> Vec<DisplayInfo> {
        (0..count)
            .map(|index| DisplayInfo {
                index,
                name: None,
                size: (1920, 1080),
                position: (1920 * index as i32, 0),
                scale_factor: 1.0,
                is_primary: index == 0,
            })
            .collect()
    }

    fn arranged(count: usize, settings: &PresentationSettings) -> Vec<(Role, usize)> {
        arrange(&displays(count), settings)
            .into_iter()
            .map(|(role, display)| (role, display.index))
            .collect()
    }

    fn stage_on(display: usize) -> PresentationSettings {
        PresentationSettings {
            extra_screens: vec![ExtraScreen {
                display,
                shows: ScreenKind::Stage,
            }],
            ..Default::default()
        }
    }

    const STAGE: Role = Role::Extra(ScreenKind::Stage);

    #[test]
    fn with_nothing_chosen_the_second_screen_is_used() {
        let settings = PresentationSettings::default();
        assert_eq!(arranged(2, &settings), [(Role::Main, 1)]);
        assert_eq!(arranged(1, &settings), [(Role::Main, 0)]);
    }

    #[test]
    fn the_congregation_does_not_take_the_stage_screen() {
        assert_eq!(arranged(3, &stage_on(1)), [(Role::Main, 2), (STAGE, 1)]);
    }

    #[test]
    fn a_screen_that_is_unplugged_is_passed_over() {
        let mut settings = stage_on(4);
        settings.display_index = Some(5);
        assert_eq!(arranged(2, &settings), [(Role::Main, 1)]);
    }

    #[test]
    fn one_screen_never_gets_two_windows() {
        let mut settings = stage_on(1);
        settings.display_index = Some(1);
        assert_eq!(arranged(2, &settings), [(Role::Main, 1)]);
    }

    #[test]
    fn without_a_screen_of_its_own_nothing_is_opened() {
        let mut settings = PresentationSettings {
            own_screen: false,
            ..Default::default()
        };
        assert!(arranged(2, &settings).is_empty());
        settings.extra_screens = stage_on(1).extra_screens;
        assert_eq!(arranged(2, &settings), [(STAGE, 1)]);
    }
}
