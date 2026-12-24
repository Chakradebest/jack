//! Courses: ready-made ones for the apps in `guides`, and ones Jack makes for any subject.
//! App lessons are taught on screen with the pointer. Other subjects are taught in a chat.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::models::ai::Ai;
use crate::permissions::Action;
use crate::{ask, begin, read_settings, rest_soon, screen, text, ApprovalRequest, Jack, Reply};

const READY_MADE: &str = include_str!("../guides/courses.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Course {
    pub id: String,
    pub name: String,
    /// The app it is taught in. `None` means it is taught in a chat.
    #[serde(default)]
    pub app: Option<String>,
    /// Each part has a name, such as "Beginner", and its lessons.
    pub parts: Vec<(String, Vec<String>)>,
    #[serde(default)]
    pub done: Vec<String>,
}

fn all(jack: &Jack) -> Reply<Vec<Course>> {
    let mut courses: Vec<Course> = jack
        .store
        .courses()
        .map_err(text)?
        .iter()
        .filter_map(|saved| serde_json::from_str(saved).ok())
        .collect();
    courses.extend(serde_json::from_str::<Vec<Course>>(READY_MADE).map_err(text)?);
    for course in &mut courses {
        course.done = jack.store.learned(&course.id).map_err(text)?;
    }
    Ok(courses)
}

#[tauri::command]
pub fn courses(jack: State<'_, Jack>) -> Reply<Vec<Course>> {
    all(&jack)
}

#[tauri::command]
pub fn set_learned(jack: State<'_, Jack>, course: String, lesson: String, done: bool) -> Reply<()> {
    let known = all(&jack)?;
    let fits = |c: &Course| c.id == course && c.parts.iter().any(|p| p.1.contains(&lesson));
    if !known.iter().any(fits) {
        return Err("That lesson no longer exists.".into());
    }
    jack.store.set_learned(&course, &lesson, done).map_err(text)
}

/// Teaches a lesson in its app, which has to be open.
#[tauri::command]
pub fn start_lesson(
    app: AppHandle,
    jack: State<'_, Jack>,
    course: String,
    lesson: String,
) -> Reply<()> {
    let course = all(&jack)?
        .into_iter()
        .find(|c| c.id == course && c.parts.iter().any(|p| p.1.contains(&lesson)))
        .ok_or("That lesson no longer exists.")?;
    let wanted = course.app.ok_or("This lesson is taught in a chat.")?;
    let options = read_settings(&jack.store)?;
    let window = screen::list(options.get("block_list"))?
        .into_iter()
        .find(|w| w.app.to_lowercase().contains(&wanted.to_lowercase()))
        .ok_or_else(|| {
            format!(
                "Open {} first, with something you can try things on. Then start this lesson.",
                course.name
            )
        })?;
    // Jack's own window would cover the app.
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.minimize();
    }
    begin(
        app,
        &jack,
        Some(window.id),
        lesson.clone(),
        Some((course.id, lesson)),
    )
}

#[derive(Deserialize)]
struct Outline {
    name: String,
    beginner: Vec<String>,
    intermediate: Vec<String>,
    advanced: Vec<String>,
}

/// Makes a course about anything.
#[tauri::command]
pub async fn make_course(app: AppHandle, jack: State<'_, Jack>, subject: String) -> Reply<String> {
    let subject = subject.trim().to_string();
    if subject.len() < 2 || subject.len() > 200 {
        return Err("Say in a few words what you want to learn.".into());
    }
    let ai = Ai::new(jack.engine.clone(), &read_settings(&jack.store)?)?;
    let prompt = format!(
        "Someone wants to learn: \"{subject}\"\n\n\
         Plan a course that starts from zero. Each lesson teaches one thing, can be done in about \
         ten minutes, and builds on the ones before. End with a small project of their own.\n\
         - name: the subject, in at most 4 words.\n\
         - beginner, intermediate, advanced: 3 to 6 lessons each. Each lesson in at most 8 plain words, saying what they will be able to do."
    );
    let lessons = serde_json::json!({
        "type": "array", "minItems": 3, "maxItems": 6, "items": { "type": "string", "maxLength": 80 }
    });
    let shape = serde_json::json!({
        "type": "object", "required": ["name", "beginner", "intermediate", "advanced"],
        "properties": { "name": { "type": "string", "maxLength": 40 }, "beginner": lessons, "intermediate": lessons, "advanced": lessons }
    });
    let outline = ai.ask_json::<Outline>(&prompt, None, shape).await;
    rest_soon(&app, ai);
    let course = to_course(outline?, jack.store.next_course().map_err(text)?);
    jack.store
        .add_course(&serde_json::to_string(&course).map_err(text)?)
        .map_err(text)?;
    Ok(course.id)
}

fn to_course(outline: Outline, number: i64) -> Course {
    let mut seen: Vec<String> = Vec::new();
    // Progress is kept by a lesson's words, so no two may be the same.
    let mut tidy = |lessons: Vec<String>| {
        let mut kept = Vec::new();
        for lesson in lessons {
            let lesson = lesson.trim().trim_end_matches('.').to_string();
            if !lesson.is_empty() && !seen.contains(&lesson) {
                seen.push(lesson.clone());
                kept.push(lesson);
            }
        }
        kept
    };
    Course {
        id: format!("own-{number}"),
        name: outline.name.trim().to_string(),
        app: None,
        parts: vec![
            ("Beginner".into(), tidy(outline.beginner)),
            ("Intermediate".into(), tidy(outline.intermediate)),
            ("Advanced".into(), tidy(outline.advanced)),
        ],
        done: vec![],
    }
}

#[tauri::command]
pub fn request_delete_course(jack: State<'_, Jack>, course: String) -> Reply<ApprovalRequest> {
    let course = all(&jack)?
        .into_iter()
        .find(|c| c.id == course && c.id.starts_with("own-"))
        .ok_or("Only your own courses can be deleted.")?;
    Ok(ask(
        &jack,
        Action::DeleteCourse {
            id: course.id,
            name: course.name,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lesson that isn't in the guide would be slower and less reliable.
    #[test]
    fn every_lesson_is_in_its_guide() {
        for course in serde_json::from_str::<Vec<Course>>(READY_MADE).unwrap() {
            let app = course.app.unwrap();
            for lesson in course.parts.iter().flat_map(|p| &p.1) {
                assert!(crate::guide::knows(&app, lesson), "{app}: {lesson}");
            }
        }
    }

    #[test]
    fn no_lesson_appears_twice() {
        let twice = || vec!["Count.".to_string(), "Count".into(), " ".into()];
        let (beginner, intermediate, advanced) = (twice(), twice(), vec!["Add".into()]);
        let course = to_course(
            Outline {
                name: " Maths ".into(),
                beginner,
                intermediate,
                advanced,
            },
            4,
        );
        assert_eq!(
            (course.id.as_str(), course.name.as_str()),
            ("own-4", "Maths")
        );
        assert_eq!(course.parts[0].1, ["Count"]);
        assert!(course.parts[1].1.is_empty());
    }
}
