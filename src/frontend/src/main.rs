use yew::prelude::*;
use yew_router::prelude::*;

mod backend_api;
use backend_api::{get_mock_courses, CourseWithProgress, LessonWithProgress};

#[derive(Clone, Routable, PartialEq)]
enum Route {
    #[at("/")]
    Home,
    #[at("/dashboard")]
    Dashboard,
    #[at("/course/:id")]
    CourseDetail { id: String },
}

fn switch(routes: Route) -> Html {
    match routes {
        Route::Home => html! { <Home /> },
        Route::Dashboard => html! { <Dashboard /> },
        Route::CourseDetail { id } => html! { <CourseDetail id={id} /> },
    }
}

#[function_component(App)]
fn app() -> Html {
    html! {
        <BrowserRouter>
            <nav class="navbar navbar-expand-lg navbar-light bg-light">
                <div class="container-fluid">
                    <Link<Route> to={Route::Home} classes="navbar-brand">{ "Decentralized AI Tutor" }</Link<Route>>
                </div>
            </nav>
            <main class="container py-4">
                <Switch<Route> render={switch} />
            </main>
        </BrowserRouter>
    }
}

#[function_component(Home)]
fn home() -> Html {
    let navigator = use_navigator().unwrap();
    let onclick = Callback::from(move |_| navigator.push(&Route::Dashboard));

    html! {
        <div class="jumbotron text-center">
            <h1 class="display-4">{ "Welcome to the Future of Learning" }</h1>
            <p class="lead">{ "An AI-driven tutoring platform on the Internet Computer." }</p>
            <hr class="my-4" />
            <p>{ "Personalized learning experiences that adapt to your pace and style." }</p>
            <button class="btn btn-primary btn-lg" {onclick}>{ "Sign In & Start Learning" }</button>
        </div>
    }
}

#[function_component(Dashboard)]
fn dashboard() -> Html {
    let courses = use_state(|| Vec::<CourseWithProgress>::new());
    let navigator = use_navigator().unwrap();

    {
        let courses = courses.clone();
        use_effect_with_deps(move |_| {
            let mock_courses = get_mock_courses();
            courses.set(mock_courses);
            || ()
        }, ());
    }

    let on_course_click = |id: String| {
        let navigator = navigator.clone();
        Callback::from(move |_| navigator.push(&Route::CourseDetail{ id: id.clone() }))
    };

    html! {
        <div>
            <h1 class="mb-4">{ "My Courses" }</h1>
            <div class="row">
                { for courses.iter().map(|course| html! {
                    <div class="col-md-4 mb-4">
                        <div class="card h-100" onclick={on_course_click(course.id.clone())} style="cursor: pointer;">
                            <div class="card-body">
                                <h5 class="card-title">{ &course.title }</h5>
                                <p class="card-text">{ format!("{} lessons", course.lessons.len()) }</p>
                            </div>
                            <div class="card-footer">
                                <div class="progress">
                                    <div class="progress-bar" role="progressbar" style={format!("width: {}%", course.progress_percent)} aria-valuenow={course.progress_percent.to_string()} aria-valuemin="0" aria-valuemax="100">
                                        { format!("{:.0}%", course.progress_percent) }
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                }) }
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct CourseDetailProps {
    pub id: String,
}

#[function_component(CourseDetail)]
fn course_detail(props: &CourseDetailProps) -> Html {
    let course = use_state(|| None::<CourseWithProgress>);

    {
        let course = course.clone();
        let props_id = props.id.clone();
        use_effect_with_deps(move |id| {
            let mock_courses = get_mock_courses();
            let found_course = mock_courses.into_iter().find(|c| &c.id == id);
            course.set(found_course);
            || ()
        }, props_id);
    }

    match course.as_ref() {
        Some(c) => html! {
            <div>
                <h1 class="mb-4">{ &c.title }</h1>
                <div class="progress mb-4">
                     <div class="progress-bar" role="progressbar" style={format!("width: {}%", c.progress_percent)} aria-valuenow={c.progress_percent.to_string()} aria-valuemin="0" aria-valuemax="100">
                         { format!("{:.0}%", c.progress_percent) }
                     </div>
                </div>
                <h2>{"Modules"}</h2>
                <ul class="list-group">
                    { for c.lessons.iter().map(|lesson| html! {
                        <li class={classes!("list-group-item", "d-flex", "justify-content-between", "align-items-center", lesson.completed.then_some("list-group-item-success"))}>
                            { &lesson.title }
                            if lesson.completed {
                                <span class="badge badge-success badge-pill">{"Completed"}</span>
                            } else {
                                <span class="badge badge-secondary badge-pill">{"In Progress"}</span>
                            }
                        </li>
                    }) }
                </ul>
            </div>
        },
        None => html! { <div>{"Course not found"}</div> },
    }
}

fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    yew::Renderer::<App>::new().render();
}