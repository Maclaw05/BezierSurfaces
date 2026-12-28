use std::path::{Path, PathBuf};

use crate::parser;
use crate::proj_core::geometry::BezierSurface;

pub struct SurfaceFilePicker {
    path: String,
    status: Option<Result<usize, String>>,
}

impl SurfaceFilePicker {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            status: None,
        }
    }

    pub fn load(&mut self) -> Option<Vec<BezierSurface>> {
        let result = parser::load_surfaces(Path::new(self.path.trim()));
        self.status = Some(result.as_ref().map(Vec::len).map_err(ToString::to_string));
        result.ok()
    }

    /// Returns the surfaces if a new file was loaded in this frame.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> Option<Vec<BezierSurface>> {
        ui.strong("Control points file");
        let path_field = ui.add(
            egui::TextEdit::singleline(&mut self.path)
                .hint_text("path to a .txt file")
                .desired_width(f32::INFINITY),
        );
        // Enter in the text field acts like the “Load” button.
        let mut load = path_field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

        ui.horizontal(|ui| {
            load |= ui.button("Load").clicked();
            if ui.button("Choose file…").clicked()
                && let Some(path) = self.pick_file()
            {
                self.path = path.display().to_string();
                load = true;
            }
        });

        let surfaces = if load { self.load() } else { None };

        match &self.status {
            Some(Ok(count)) => {
                ui.label(format!("Loaded surfaces: {count}"));
            }
            Some(Err(message)) => {
                ui.colored_label(ui.visuals().error_fg_color, message);
            }
            None => {}
        }

        surfaces
    }

    /// Blocks the app until the dialog is closed.
    fn pick_file(&self) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Choose a control points file")
            .add_filter("Text files", &["txt"])
            .add_filter("All files", &["*"]);
        if let Some(dir) = Path::new(self.path.trim())
            .parent()
            .filter(|dir| dir.is_dir())
        {
            dialog = dialog.set_directory(dir);
        }
        dialog.pick_file()
    }
}
