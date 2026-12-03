/// (slug, name, description, graph json)
pub const TEMPLATES: &[(&str, &str, &str, &str)] = &[
    (
        "expense-approval",
        "Expense approval",
        "Notify a channel, ask a manager, then record the result.",
        r#"{"version":1,"nodes":[
        {"id":"notify","name":"Announce request","type":"http_request","method":"POST","url":"https://hooks.example.com/replace-me","headers":{"Content-Type":"application/json"},"body":"{\"text\":\"Expense {{trigger.amount}} requested by {{trigger.name}}\"}"},
        {"id":"approve","name":"Manager approval","type":"approval","message":"Approve expense {{trigger.amount}} from {{trigger.name}}?","notify_url":"https://hooks.example.com/replace-me","timeout_hours":72},
        {"id":"record","name":"Record approval","type":"http_request","method":"POST","url":"https://hooks.example.com/replace-me","headers":{"Content-Type":"application/json"},"body":"{\"expense\":\"{{trigger.id}}\",\"decision\":\"{{steps.approve.decision}}\"}"}]}"#,
    ),
    (
        "trial-onboarding",
        "Trial onboarding sequence",
        "Welcome, wait three days, nudge only if the user has not activated.",
        r#"{"version":1,"nodes":[
        {"id":"welcome","name":"Welcome message","type":"http_request","method":"POST","url":"https://hooks.example.com/replace-me","headers":{"Content-Type":"application/json"},"body":"{\"to\":\"{{trigger.email}}\",\"template\":\"welcome\"}"},
        {"id":"wait3","name":"Wait 3 days","type":"delay","amount":3,"unit":"days"},
        {"id":"nudge","name":"Nudge","type":"http_request","method":"POST","url":"https://hooks.example.com/replace-me","headers":{"Content-Type":"application/json"},"body":"{\"to\":\"{{trigger.email}}\",\"template\":\"tips\"}"}]}"#,
    ),
    (
        "payment-confirmation",
        "Payment confirmation wait",
        "Create an invoice, wait for the payment webhook, then fulfil.",
        r#"{"version":1,"nodes":[
        {"id":"invoice","name":"Create invoice","type":"http_request","method":"POST","url":"https://hooks.example.com/replace-me","headers":{"Content-Type":"application/json"},"body":"{\"order\":\"{{trigger.order_id}}\"}"},
        {"id":"paid","name":"Wait for payment","type":"wait_webhook","notify_url":"https://hooks.example.com/replace-me","timeout_hours":48},
        {"id":"paid_ok","name":"Only if paid","type":"condition","left":"{{steps.paid.status}}","op":"eq","right":"paid"},
        {"id":"fulfil","name":"Fulfil order","type":"http_request","method":"POST","url":"https://hooks.example.com/replace-me","headers":{"Content-Type":"application/json"},"body":"{\"order\":\"{{trigger.order_id}}\"}"}]}"#,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::graph::Graph;

    #[test]
    fn every_template_is_a_valid_graph() {
        for (slug, _, _, json) in TEMPLATES {
            let graph = Graph::parse(json).unwrap_or_else(|e| panic!("{slug}: {e}"));
            graph.validate().unwrap_or_else(|e| panic!("{slug}: {e}"));
        }
    }
}
