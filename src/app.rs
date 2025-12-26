use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};
use egui_plot::{Line, Plot, PlotPoints};
use noise::{
    Fbm, MultiFractal, NoiseFn, OpenSimplex, Perlin, Simplex, SuperSimplex, Value, Worley,
};

#[derive(Default, Clone, Copy, PartialEq)]
enum NoiseType {
    #[default]
    Perlin,
    Simplex,
    OpenSimplex,
    SuperSimplex,
    Value,
    Worley,
}

impl NoiseType {
    const ALL: [Self; 6] = [
        Self::Perlin,
        Self::Simplex,
        Self::OpenSimplex,
        Self::SuperSimplex,
        Self::Value,
        Self::Worley,
    ];

    fn name(&self) -> &'static str {
        match self {
            Self::Perlin => "Perlin",
            Self::Simplex => "Simplex",
            Self::OpenSimplex => "OpenSimplex",
            Self::SuperSimplex => "SuperSimplex",
            Self::Value => "Value",
            Self::Worley => "Worley",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
enum DisplayMode {
    #[default]
    Graph1D,
    Texture2D,
}

#[derive(Clone, PartialEq)]
struct NoiseSettings {
    noise_type: NoiseType,
    seed: u32,
    frequency: f64,
    octaves: usize,
    lacunarity: f64,
    persistence: f64,
}

impl Default for NoiseSettings {
    fn default() -> Self {
        Self {
            noise_type: NoiseType::default(),
            seed: 0,
            frequency: 0.02,
            octaves: 4,
            lacunarity: 2.0,
            persistence: 0.5,
        }
    }
}

impl NoiseSettings {
    fn build_generator(&self) -> Box<dyn NoiseFn<f64, 2>> {
        macro_rules! make_fbm {
            ($base:ty) => {{
                let gen = Fbm::<$base>::new(self.seed)
                    .set_frequency(self.frequency)
                    .set_octaves(self.octaves)
                    .set_lacunarity(self.lacunarity)
                    .set_persistence(self.persistence);
                Box::new(gen) as Box<dyn NoiseFn<f64, 2>>
            }};
        }

        macro_rules! make_simple {
            ($base:ty) => {{
                let gen = noise::ScalePoint::new(<$base>::new(self.seed)).set_scale(self.frequency);
                Box::new(gen) as Box<dyn NoiseFn<f64, 2>>
            }};
        }

        if self.octaves <= 1 {
            match self.noise_type {
                NoiseType::Perlin => make_simple!(Perlin),
                NoiseType::Simplex => make_simple!(Simplex),
                NoiseType::OpenSimplex => make_simple!(OpenSimplex),
                NoiseType::SuperSimplex => make_simple!(SuperSimplex),
                NoiseType::Value => make_simple!(Value),
                NoiseType::Worley => make_simple!(Worley),
            }
        } else {
            match self.noise_type {
                NoiseType::Perlin => make_fbm!(Perlin),
                NoiseType::Simplex => make_fbm!(Simplex),
                NoiseType::OpenSimplex => make_fbm!(OpenSimplex),
                NoiseType::SuperSimplex => make_fbm!(SuperSimplex),
                NoiseType::Value => make_fbm!(Value),
                NoiseType::Worley => make_fbm!(Worley),
            }
        }
    }
}

pub struct NoiseApp {
    settings: NoiseSettings,
    display_mode: DisplayMode,
    resolution: usize,
    texture: Option<TextureHandle>,
    generator: Box<dyn NoiseFn<f64, 2>>,
    dirty: bool,
}

impl Default for NoiseApp {
    fn default() -> Self {
        let settings = NoiseSettings::default();
        let generator = settings.build_generator();
        Self {
            settings,
            display_mode: DisplayMode::default(),
            resolution: 256,
            texture: None,
            generator,
            dirty: true,
        }
    }
}

impl NoiseApp {
    fn rebuild_generator(&mut self) {
        self.generator = self.settings.build_generator();
        self.dirty = true;
    }

    fn generate_texture(&self, ctx: &egui::Context) -> TextureHandle {
        let size = self.resolution;
        let mut pixels = Vec::with_capacity(size * size);

        for y in 0..size {
            for x in 0..size {
                let value = self.generator.get([x as f64, y as f64]);
                let normalized = ((value + 1.0) * 0.5).clamp(0.0, 1.0);
                let gray = (normalized * 255.0) as u8;
                pixels.push(Color32::from_gray(gray));
            }
        }

        let image = ColorImage {
            size: [size, size],
            pixels,
        };

        ctx.load_texture("noise_texture", image, TextureOptions::LINEAR)
    }

    fn generate_graph_points(&self) -> PlotPoints<'static> {
        let points: Vec<[f64; 2]> = (0..self.resolution)
            .map(|i| {
                let x = i as f64;
                let y = self.generator.get([x, 0.0]);
                [x, y]
            })
            .collect();

        PlotPoints::new(points)
    }

    fn ui_controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Noise Settings");
        ui.separator();

        let mut needs_rebuild = false;

        ui.horizontal(|ui| {
            ui.label("Type:");
            egui::ComboBox::from_id_salt("noise_type")
                .selected_text(self.settings.noise_type.name())
                .show_ui(ui, |ui| {
                    for noise_type in NoiseType::ALL {
                        if ui
                            .selectable_value(
                                &mut self.settings.noise_type,
                                noise_type,
                                noise_type.name(),
                            )
                            .changed()
                        {
                            needs_rebuild = true;
                        }
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("Display:");
            if ui
                .selectable_value(&mut self.display_mode, DisplayMode::Graph1D, "1D Graph")
                .changed()
            {
                self.dirty = true;
            }
            if ui
                .selectable_value(&mut self.display_mode, DisplayMode::Texture2D, "2D Texture")
                .changed()
            {
                self.dirty = true;
            }
        });

        ui.separator();

        let mut seed_i32 = self.settings.seed as i32;
        if ui
            .add(egui::Slider::new(&mut seed_i32, 0..=1000).text("Seed"))
            .changed()
        {
            self.settings.seed = seed_i32 as u32;
            needs_rebuild = true;
        }

        if ui
            .add(
                egui::Slider::new(&mut self.settings.frequency, 0.001..=0.5)
                    .logarithmic(true)
                    .text("Frequency"),
            )
            .changed()
        {
            needs_rebuild = true;
        }

        if ui
            .add(egui::Slider::new(&mut self.settings.octaves, 1..=8).text("Octaves"))
            .changed()
        {
            needs_rebuild = true;
        }

        if self.settings.octaves > 1 {
            if ui
                .add(egui::Slider::new(&mut self.settings.lacunarity, 1.0..=4.0).text("Lacunarity"))
                .changed()
            {
                needs_rebuild = true;
            }

            if ui
                .add(
                    egui::Slider::new(&mut self.settings.persistence, 0.1..=1.0)
                        .text("Persistence"),
                )
                .changed()
            {
                needs_rebuild = true;
            }
        }

        ui.separator();

        if ui
            .add(egui::Slider::new(&mut self.resolution, 64..=1024).text("Resolution"))
            .changed()
        {
            self.dirty = true;
        }

        if needs_rebuild {
            self.rebuild_generator();
        }
    }

    fn ui_display(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        match self.display_mode {
            DisplayMode::Graph1D => {
                let points = self.generate_graph_points();
                Plot::new("noise_plot")
                    .height(ui.available_height())
                    .show(ui, |plot_ui| {
                        plot_ui.line(Line::new(points).name("noise"));
                    });
            }
            DisplayMode::Texture2D => {
                if self.dirty || self.texture.is_none() {
                    self.texture = Some(self.generate_texture(ctx));
                    self.dirty = false;
                }

                if let Some(texture) = &self.texture {
                    let available = ui.available_size();
                    let size = available.min_elem();
                    ui.image(egui::load::SizedTexture::new(
                        texture.id(),
                        egui::vec2(size, size),
                    ));
                }
            }
        }
    }
}

impl eframe::App for NoiseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("controls").show(ctx, |ui| {
            self.ui_controls(ui);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            self.ui_display(ui, ctx);
        });
    }
}
