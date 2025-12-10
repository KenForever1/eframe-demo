
use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 300.0])
            .with_min_inner_size([300.0, 220.0]),
            // .with_icon(
            //     // NOTE: Adding an icon is optional
            //     eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..])
            //         .expect("Failed to load icon"),
            // ),
        ..Default::default()
    };

    eframe::run_native(
        "My Eframe App",
        options,
        Box::new(|_cc| Ok(Box::<MyApp>::default())),
    )
}

#[derive(Default)]
struct MyApp {
    counter: i32,
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Hello Cross-Platform World!");
            ui.separator();
            
            if ui.button("Click me!").clicked() {
                self.counter += 1;
            }
            
            ui.label(format!("Count: {}", self.counter));
            
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Platform:");
                ui.monospace(std::env::consts::OS);
            });
        });
    }
}
