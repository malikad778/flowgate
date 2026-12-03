use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::workflow::Resume;

pub async fn decided(
    Params(node): Params<String>,
    resume: Resume<String>,
) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Approvals/Decided",
        props! {
            node,
            decision => resume.value,
            recorded => format!("{:?}", resume.outcome),
        },
    ))
}
