//! Rerun templates: the placeholders a stored or default rerun carries, and
//! how a run's failed ids fill them.

/// The regex metacharacters `{ids_regex}` escapes, beside the backslash.
const REGEX_META: &str = "[].*^$+?(){}|";

/// A rerun template with its placeholders filled by `ids`, or `None` when the
/// command must run whole: no ids, or an id holding `'`, which the single
/// quotes around each cannot carry. `{ids}` takes each id single-quoted and
/// space-separated, `{ids_regex}` one single-quoted alternation of the escaped
/// ids, and `{ids_each:<flag>}` each id single-quoted after its own `<flag>`.
/// `{ids_methods}` takes each id's method single-quoted and space-separated,
/// and `{ids_filter:<property>}` one single-quoted VSTest filter matching each
/// method by `<property>=`.
pub(crate) fn fill_rerun(template: &str, ids: &[String]) -> Option<String> {
    if ids.is_empty() || ids.iter().any(|id| id.contains('\'')) {
        return None;
    }
    let quoted: Vec<String> = ids.iter().map(|id| format!("'{id}'")).collect();
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        if let Some(after) = tail.strip_prefix("{ids}") {
            out.push_str(&quoted.join(" "));
            rest = after;
        } else if let Some(after) = tail.strip_prefix("{ids_regex}") {
            let alternation: Vec<String> = ids.iter().map(|id| escape_regex(id)).collect();
            out.push_str(&format!("'{}'", alternation.join("|")));
            rest = after;
        } else if let Some((flag, after)) = tail
            .strip_prefix("{ids_each:")
            .and_then(|after| after.split_once('}'))
        {
            let each: Vec<String> = quoted.iter().map(|id| format!("{flag} {id}")).collect();
            out.push_str(&each.join(" "));
            rest = after;
        } else if let Some(after) = tail.strip_prefix("{ids_methods}") {
            let each: Vec<String> = methods(ids).iter().map(|m| format!("'{m}'")).collect();
            out.push_str(&each.join(" "));
            rest = after;
        } else if let Some((property, after)) = tail
            .strip_prefix("{ids_filter:")
            .and_then(|after| after.split_once('}'))
        {
            let terms: Vec<String> = methods(ids)
                .iter()
                .map(|m| format!("{property}={}", escape_filter(m)))
                .collect();
            out.push_str(&format!("'{}'", terms.join("|")));
            rest = after;
        } else {
            out.push('{');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    Some(out)
}

/// An id's ` > ` separators turned to single spaces and every regex
/// metacharacter backslash-escaped.
pub(crate) fn escape_regex(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for c in id.replace(" > ", " ").chars() {
        if c == '\\' || REGEX_META.contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// A .NET test name less the argument list a theory's display name ends in,
/// which `FullyQualifiedName` and `--filter-method` never carry. A name that
/// does not end in `)` has none, and keeps any parentheses inside it.
pub(super) fn without_arguments(name: &str) -> &str {
    match name.find('(') {
        Some(at) if name.ends_with(')') => name[..at].trim_end(),
        _ => name,
    }
}

/// Each id's method, first seen first and named once.
fn methods(ids: &[String]) -> Vec<&str> {
    let mut seen = Vec::new();
    for id in ids {
        let method = without_arguments(id);
        if !seen.contains(&method) {
            seen.push(method);
        }
    }
    seen
}

/// A VSTest filter value with its operator characters backslash-escaped and
/// a comma, which a generic type's name holds, written `%2C`.
fn escape_filter(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' | '(' | ')' | '&' | '|' | '=' | '!' | '~' => {
                out.push('\\');
                out.push(c);
            }
            ',' => out.push_str("%2C"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_rerun_names_each_method_once_without_its_theory_arguments() {
        let theory = ids(&["Ns.C.Adds(a: 1)", "Ns.C.Adds(a: 2)", "Ns.C<A,B>.Is"]);
        assert_eq!(
            fill_rerun("dotnet test -- --filter-method {ids_methods}", &theory).as_deref(),
            Some("dotnet test -- --filter-method 'Ns.C.Adds' 'Ns.C<A,B>.Is'")
        );
        assert_eq!(
            fill_rerun(
                "dotnet test --filter {ids_filter:FullyQualifiedName}",
                &theory
            )
            .as_deref(),
            Some(
                r"dotnet test --filter 'FullyQualifiedName=Ns.C.Adds|FullyQualifiedName=Ns.C<A%2CB>.Is'"
            )
        );
        assert_eq!(escape_filter(r"a\b|c=d!~&"), r"a\\b\|c\=d\!\~\&");
    }

    #[test]
    fn a_rerun_keeps_parentheses_inside_a_test_name() {
        let named = ids(&["Ns.Mod.handles (empty) input", "Ns.Mod.adds (a: 1)"]);
        assert_eq!(
            fill_rerun("{ids_methods}", &named).as_deref(),
            Some("'Ns.Mod.handles (empty) input' 'Ns.Mod.adds'")
        );
        assert_eq!(
            fill_rerun("{ids_filter:FullyQualifiedName}", &named).as_deref(),
            Some(
                r"'FullyQualifiedName=Ns.Mod.handles \(empty\) input|FullyQualifiedName=Ns.Mod.adds'"
            )
        );
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| (*id).to_string()).collect()
    }

    #[test]
    fn fill_rerun_fills_each_placeholder() {
        let two = ids(&["a::b", "c > d.e"]);
        assert_eq!(
            fill_rerun("cargo test {ids} --exact", &two).as_deref(),
            Some("cargo test 'a::b' 'c > d.e' --exact")
        );
        assert_eq!(
            fill_rerun("bun test -t {ids_regex}", &two).as_deref(),
            Some(r"bun test -t 'a::b|c d\.e'")
        );
        assert_eq!(
            fill_rerun("dotnet test {ids_each:--filter-method}", &two).as_deref(),
            Some("dotnet test --filter-method 'a::b' --filter-method 'c > d.e'")
        );
        assert_eq!(
            fill_rerun("x {other} {ids}", &ids(&["a"])).as_deref(),
            Some("x {other} 'a'")
        );
    }

    #[test]
    fn fill_rerun_runs_whole_without_ids_or_with_a_quote() {
        assert_eq!(fill_rerun("cargo test {ids}", &[]), None);
        assert_eq!(fill_rerun("cargo test {ids}", &ids(&["a", "it's"])), None);
    }

    #[test]
    fn escape_regex_escapes_metacharacters_and_backslashes() {
        assert_eq!(escape_regex(r"a(b)[c]*\d"), r"a\(b\)\[c\]\*\\d");
    }
}
