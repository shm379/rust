use laravel::prelude::*;
use laravel::view::Html;

#[laravel::query]
pub struct CounterQuery {
    #[default]
    count: i32,
}

const LIMIT: i32 = 1_000;

fn counter(count: i32) -> String {
    let count = count.clamp(-LIMIT, LIMIT);
    let previous = (count - 1).max(-LIMIT);
    let next = (count + 1).min(LIMIT);
    format!(
        r#"<form id="rustwire-counter" method="get" action="/rustwire-preview">
    <p>Count: <output aria-live="polite">{count}</output></p>
    <button type="submit" name="count" value="{previous}">−</button>
    <button type="submit" name="count" value="{next}">+</button>
    <button type="submit" name="count" value="0">Reset</button>
</form>"#
    )
}

pub async fn show(Query(input): Query<CounterQuery>) -> Html {
    Html::raw(format!(
        r#"<!doctype html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>HTML-first reactivity preview</title>
    <script src="/rustwire-preview.js" defer></script>
</head>
<body>
    <main>
        <h1>HTML-first reactivity preview</h1>
        <p>A read-only server-rendered counter, with progressive enhancement.</p>
        {}
    </main>
</body>
</html>"#,
        counter(input.count)
    ))
}

pub async fn fragment(Query(input): Query<CounterQuery>) -> Html {
    Html::raw(counter(input.count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_current_value_and_actions() {
        let html = counter(4);
        assert!(html.contains("<output aria-live=\"polite\">4</output>"));
        assert!(html.contains("value=\"3\""));
        assert!(html.contains("value=\"5\""));
    }

    #[test]
    fn clamps_both_edges() {
        assert!(counter(i32::MAX).contains(">1000</output>"));
        assert!(counter(i32::MIN).contains(">-1000</output>"));
    }
}
