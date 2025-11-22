use eframe::egui;

struct TodoItem {
    id: usize,
    text: String,
    completed: bool,
}

#[derive(PartialEq)]
enum Filter {
    All,
    Active,
    Completed,
}

struct TodoApp {
    todos: Vec<TodoItem>,
    next_id: usize,
    input_text: String,
    filter: Filter,
}

impl Default for TodoApp {
    fn default() -> Self {
        Self {
            todos: Vec::new(),
            next_id: 0,
            input_text: String::new(),
            filter: Filter::All,
        }
    }
}

impl eframe::App for TodoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Sidebar
        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(200.0)
            .min_width(150.0)
            .show(ctx, |ui| {
                ui.heading("Todo List");
                ui.separator();

                // Statistics
                let total = self.todos.len();
                let completed = self.todos.iter().filter(|t| t.completed).count();
                let pending = total - completed;

                ui.label("Statistics");
                ui.separator();
                ui.label(format!("Total: {}", total));
                ui.label(format!("Completed: {}", completed));
                ui.label(format!("Pending: {}", pending));

                ui.separator();

                // Filter options
                ui.label("Filter");
                ui.separator();
                ui.radio_value(&mut self.filter, Filter::All, "All");
                ui.radio_value(&mut self.filter, Filter::Active, "Active");
                ui.radio_value(&mut self.filter, Filter::Completed, "Completed");

                ui.separator();

                // Clear completed button
                if ui.button("Clear Completed").clicked() {
                    self.todos.retain(|todo| !todo.completed);
                }
            });

        // Main content
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Todo List");

            ui.separator();

            // Input field and add button
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.input_text);
                if ui.button("Add").clicked() {
                    if !self.input_text.trim().is_empty() {
                        self.todos.push(TodoItem {
                            id: self.next_id,
                            text: self.input_text.clone(),
                            completed: false,
                        });
                        self.next_id += 1;
                        self.input_text.clear();
                    }
                }
            });

            ui.separator();

            // Display todo list
            ui.heading("Tasks");
            ui.separator();

            let mut to_remove = Vec::new();

            for todo in &mut self.todos {
                let should_show = match self.filter {
                    Filter::All => true,
                    Filter::Active => !todo.completed,
                    Filter::Completed => todo.completed,
                };

                if should_show {
                    ui.horizontal(|ui| {
                        // Checkbox
                        ui.checkbox(&mut todo.completed, "");

                        // Task text (strikethrough if completed)
                        let text = if todo.completed {
                            format!("~~{}~~", todo.text)
                        } else {
                            todo.text.clone()
                        };
                        ui.label(text);

                        // Delete button
                        if ui.button("Delete").clicked() {
                            to_remove.push(todo.id);
                        }
                    });
                }
            }

            // Remove marked tasks
            self.todos.retain(|todo| !to_remove.contains(&todo.id));
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 600.0])
            .with_title("Todo List"),
        ..Default::default()
    };

    eframe::run_native(
        "Todo List",
        options,
        Box::new(|_cc| Box::new(TodoApp::default())),
    )
}
