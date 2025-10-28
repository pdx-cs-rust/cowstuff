use std::borrow::Cow;

fn capitalize(s: Cow<'_, str>) -> Cow<'_, str> {
    if let Some(first) = s.chars().next() {
        if first.is_uppercase() {
            s
        } else {
            let mut result = String::new();
            for c in first.to_uppercase() {
                result.push(c);
            }
            for c in s.chars().skip(1) {
                result.push(c);
            }
            Cow::from(result)
        }
    } else {
        s
    }
}

#[test]
fn test_capitalize() {
    assert_eq!("Hello, world!", capitalize("Hello, world!".into()));
    assert_eq!("Hello, world!", capitalize("hello, world!".into()));
    assert!(capitalize("".into()).is_empty());
}

fn main() {
    let tocow = std::env::args().nth(1).unwrap();
    let capped = capitalize(tocow.into());
    let mut capped = capped.into_owned();
    let _ = capped.pop();
    // println!("{}", tocow);
    println!("{}", capped);
}
