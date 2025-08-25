use candid::{CandidType, Deserialize, Principal};
use ic_cdk::api::caller;
use std::collections::HashMap;

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub content: String,
    pub completed_by: Vec<Principal>,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct Course {
    pub id: String,
    pub title: String,
    pub lessons: Vec<Lesson>,
}

#[derive(CandidType, Deserialize, Clone, Debug, Default)]
pub struct UserProgress {
    pub completed_lessons: Vec<String>, // lesson ids
}

thread_local! {
    static COURSES: std::cell::RefCell<HashMap<String, Course>> = std::cell::RefCell::new(HashMap::new());
    static USER_PROGRESS: std::cell::RefCell<HashMap<Principal, UserProgress>> = std::cell::RefCell::new(HashMap::new());
}

#[ic_cdk::init]
fn init() {
    let mut courses = HashMap::new();
    let mut blockchain_lessons = vec![
        Lesson {
            id: "lesson1".to_string(),
            title: "Intro to Blockchain".to_string(),
            content: "Blockchain basics...".to_string(),
            completed_by: vec![],
        },
        Lesson {
            id: "lesson2".to_string(),
            title: "Consensus Mechanisms".to_string(),
            content: "How consensus works...".to_string(),
            completed_by: vec![],
        },
    ];
    let blockchain_course = Course {
        id: "course1".to_string(),
        title: "Blockchain Fundamentals".to_string(),
        lessons: blockchain_lessons,
    };
    let dapp_lessons = vec![
        Lesson {
            id: "lesson3".to_string(),
            title: "What are DApps?".to_string(),
            content: "Introduction to DApps...".to_string(),
            completed_by: vec![],
        },
        Lesson {
            id: "lesson4".to_string(),
            title: "Building Your First DApp".to_string(),
            content: "Step-by-step DApp...".to_string(),
            completed_by: vec![],
        },
    ];
    let dapp_course = Course {
        id: "course2".to_string(),
        title: "DApp Development".to_string(),
        lessons: dapp_lessons,
    };
    courses.insert(blockchain_course.id.clone(), blockchain_course);
    courses.insert(dapp_course.id.clone(), dapp_course);
    COURSES.with(|c| *c.borrow_mut() = courses);
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct LessonWithProgress {
    pub id: String,
    pub title: String,
    pub content: String,
    pub completed: bool,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct CourseWithProgress {
    pub id: String,
    pub title: String,
    pub lessons: Vec<LessonWithProgress>,
    pub progress_percent: f32,
}

#[ic_cdk::query]
fn get_courses_with_progress() -> Vec<CourseWithProgress> {
    let user = caller();
    let user_progress = USER_PROGRESS.with(|up| up.borrow().get(&user).cloned().unwrap_or_default());
    COURSES.with(|c| {
        c.borrow().values().cloned().map(|course| {
            let mut completed_count = 0;
            let lessons_with_progress = course.lessons.iter().map(|lesson| {
                let completed = user_progress.completed_lessons.contains(&lesson.id);
                if completed { completed_count += 1; }
                LessonWithProgress {
                    id: lesson.id.clone(),
                    title: lesson.title.clone(),
                    content: lesson.content.clone(),
                    completed,
                }
            }).collect::<Vec<_>>();
            let progress_percent = if course.lessons.len() > 0 {
                (completed_count as f32) / (course.lessons.len() as f32) * 100.0
            } else { 0.0 };
            CourseWithProgress {
                id: course.id,
                title: course.title,
                lessons: lessons_with_progress,
                progress_percent,
            }
        }).collect()
    })
}

#[ic_cdk::query]
fn get_course(course_id: String) -> Option<Course> {
    COURSES.with(|c| c.borrow().get(&course_id).cloned())
}

#[ic_cdk::query]
fn get_user_progress() -> UserProgress {
    let user = caller();
    USER_PROGRESS.with(|up| up.borrow().get(&user).cloned().unwrap_or_default())
}

#[ic_cdk::update]
fn complete_lesson(lesson_id: String) {
    let user = caller();
    USER_PROGRESS.with(|up| {
        let mut up_map = up.borrow_mut();
        let entry = up_map.entry(user).or_insert_with(UserProgress::default);
        if !entry.completed_lessons.contains(&lesson_id) {
            entry.completed_lessons.push(lesson_id.clone());
        }
    });
    // Optionally, mark lesson as completed by user in the lesson struct
    COURSES.with(|c| {
        let mut courses = c.borrow_mut();
        for course in courses.values_mut() {
            for lesson in course.lessons.iter_mut() {
                if lesson.id == lesson_id && !lesson.completed_by.contains(&user) {
                    lesson.completed_by.push(user);
                }
            }
        }
    });
}

#[ic_cdk::query]
fn get_course_progress(course_id: String) -> f32 {
    let user = caller();
    let course = COURSES.with(|c| c.borrow().get(&course_id).cloned());
    let progress = USER_PROGRESS.with(|up| up.borrow().get(&user).cloned());
    match (course, progress) {
        (Some(course), Some(progress)) => {
            let total = course.lessons.len() as f32;
            let completed = course.lessons.iter().filter(|l| progress.completed_lessons.contains(&l.id)).count() as f32;
            if total > 0.0 { completed / total } else { 0.0 }
        },
        _ => 0.0
    }
}

candid::export_service!();
