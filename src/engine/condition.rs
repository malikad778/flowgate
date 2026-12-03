use super::graph::Op;

pub fn evaluate(left: &str, op: &Op, right: &str) -> bool {
    match op {
        Op::Eq => left == right,
        Op::Ne => left != right,
        Op::Gt => numbers(left, right).is_some_and(|(l, r)| l > r),
        Op::Lt => numbers(left, right).is_some_and(|(l, r)| l < r),
        Op::Contains => left.contains(right),
        Op::Exists => !left.trim().is_empty(),
    }
}

fn numbers(left: &str, right: &str) -> Option<(f64, f64)> {
    Some((left.trim().parse().ok()?, right.trim().parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_every_operator() {
        assert!(evaluate("a", &Op::Eq, "a"));
        assert!(evaluate("a", &Op::Ne, "b"));
        assert!(evaluate("1500", &Op::Gt, "1000"));
        assert!(!evaluate("5", &Op::Gt, "1000"));
        assert!(!evaluate("abc", &Op::Gt, "1")); // non-numeric -> false
        assert!(evaluate("5", &Op::Lt, "10"));
        assert!(evaluate("hello world", &Op::Contains, "world"));
        assert!(evaluate("x", &Op::Exists, ""));
        assert!(!evaluate("  ", &Op::Exists, ""));
    }
}
