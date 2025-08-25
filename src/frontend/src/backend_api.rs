use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct LessonWithProgress {
    pub id: String,
    pub title: String,
    pub content: String,
    pub completed: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct CourseWithProgress {
    pub id: String,
    pub title: String,
    pub lessons: Vec<LessonWithProgress>,
    pub progress_percent: f32,
}


pub fn get_mock_courses() -> Vec<CourseWithProgress> {
    vec![
        CourseWithProgress {
            id: "course1".to_string(),
            title: "Blockchain Fundamentals".to_string(),
            lessons: vec![
                LessonWithProgress {
                    id: "lesson1".to_string(),
                    title: "Intro to Blockchain".to_string(),
                    content: "Blockchain basics...".to_string(),
                    completed: true,
                },
                LessonWithProgress {
                    id: "lesson2".to_string(),
                    title: "Consensus Mechanisms".to_string(),
                    content: "How consensus works...".to_string(),
                    completed: false,
                },
            ],
            progress_percent: 50.0,
        },
        CourseWithProgress {
            id: "course2".to_string(),
            title: "DApp Development".to_string(),
            lessons: vec![
                LessonWithProgress {
                    id: "lesson3".to_string(),
                    title: "What are DApps?".to_string(),
                    content: "Introduction to DApps...".to_string(),
                    completed: true,
                },
                LessonWithProgress {
                    id: "lesson4".to_string(),
                    title: "Building Your First DApp".to_string(),
                    content: "Step-by-step DApp...".to_string(),
                    completed: true,
                },
            ],
            progress_percent: 100.0,
        },
    ]
}
