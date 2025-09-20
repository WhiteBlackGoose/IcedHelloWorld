use async_stream::stream;
use iced::widget::{button, column, progress_bar, text};
use iced::{Alignment, Background, Color, Length, Radians, Task};
use iced::{Element, Theme, application};
use rand::{Rng as _, SeedableRng};
use std::collections::BTreeMap;
use std::f32;
use std::time::Duration;
use tokio::time::interval;

pub fn main() -> iced::Result {
    application("Iced Hello World", update, view)
        .theme(|_| Theme::Light)
        .centered()
        .run()
}

#[derive(Debug, Default)]
struct App {
    progresses: BTreeMap<u64, f32>,
    last_pb_id: u64,
}

#[derive(Debug, Clone)]
enum Message {
    AddProgressBar,
    SetProgress(u64, f32),
    DeleteProgressBar(u64),
}

fn update(app: &mut App, msg: Message) -> Task<Message> {
    match msg {
        Message::AddProgressBar => {
            app.last_pb_id += 1;
            let id = app.last_pb_id;
            Task::stream(stream! {
                let count = 1000;
                let mut int = interval(Duration::from_millis(rand::random_range(5..40)));
                for i in 0..count {
                    yield Message::SetProgress(id, i as f32 / count as f32);
                    int.tick().await;
                }
                yield Message::DeleteProgressBar(id);
            })
        }
        Message::SetProgress(id, val) => {
            app.progresses.insert(id, val);
            Task::none()
        }
        Message::DeleteProgressBar(id) => {
            app.progresses.remove(&id);
            Task::none()
        }
    }
}

fn view(app: &App) -> Element<Message> {
    let top = column![
        text("Progressbar Race").size(24),
        button("Add Progressbar")
            .on_press(Message::AddProgressBar)
            .style(|_, status| {
                button::Style {
                    border: iced::Border {
                        radius: iced::border::radius(100),
                        ..Default::default()
                    },
                    background: Some(match status {
                        button::Status::Active => {
                            Background::Color(Color::from_rgb8(123, 164, 255))
                        }
                        button::Status::Hovered => {
                            Background::Color(Color::from_rgb8(200, 200, 255))
                        }
                        button::Status::Pressed => {
                            Background::Color(Color::from_rgb8(230, 230, 255))
                        }
                        _ => todo!(),
                    }),
                    ..Default::default()
                }
            })
            .padding(30)
    ]
    .spacing(16)
    .width(Length::Fill)
    .align_x(Alignment::Center);

    let mut col = column![];
    for (key, prog) in &app.progresses {
        col = col.push(progress_bar(0.0..=1.0, *prog).style(|_| {
            let mut rng = rand::rngs::StdRng::seed_from_u64(*key);
            progress_bar::Style {
                background: iced::Background::Color(Color::from_rgb8(128, 64, 64)),
                bar: iced::Background::Gradient(iced::Gradient::Linear(
                    iced::gradient::Linear::new(Radians(f32::consts::PI / 2.0))
                        .add_stop(
                            0.3,
                            Color::from_rgb8(rng.random(), rng.random(), rng.random()),
                        )
                        .add_stop(0.7, Color::from_rgb8(128, 128, 255)),
                )),
                border: iced::Border::default(),
            }
        }));
    }
    column![top, col.spacing(4)]
        .width(Length::Fill)
        .spacing(16)
        .into()
}
