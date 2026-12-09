use unit3_practice::classify;

fn main() {
    assert_eq!(classify(Some(60)), "Pass");
    assert_eq!(classify(Some(50)), "Pass");
    assert_eq!(classify(Some(0)), "Fail");
    assert_eq!(classify(None), "Missing");

    // Destructuring: give names to the parts of a tuple.
    let (name, score) = ("Ashish", 70);
    assert_eq!(name, "Ashish");
    assert_eq!(score, 70);

    // if let handles one pattern; other shapes can be ignored.
    let result = Some(2);
    if let Some(index) = result {
        assert_eq!(index, 2);
    }

    // while let repeats while a pattern matches.
    let values = vec![10, 20];
    let mut iterator = values.iter();
    let mut total = 0;
    while let Some(value) = iterator.next() {
        total += *value;
    }
    assert_eq!(total, 30);

    // Alternatives and inclusive ranges.
    let code = 3;
    let category = match code {
        0 | 1 => "small",
        2..=5 => "medium",
        _ => "other",
    };
    assert_eq!(category, "medium");

    println!("Pattern checks passed");
}
