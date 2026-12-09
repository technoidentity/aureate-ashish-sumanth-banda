fn apply<F: Fn(i32) -> i32>(value: i32, operation: F) -> i32 {
    operation(value)
}

fn main() {
    // A parameter is supplied when calling the closure.
    let greet = |name: &str| format!("Hello, {name}");
    assert_eq!(greet("Ashish"), "Hello, Ashish");

    // A capture is obtained from the surrounding scope.
    let bonus = 10;
    let add_bonus = |score| score + bonus;
    assert_eq!(add_bonus(70), 80);
    assert_eq!(apply(70, add_bonus), 80);

    // FnMut: calling needs mutable access because it changes the counter.
    let mut count = 0;
    let mut increment = || {
        count += 1;
        count
    };
    assert_eq!(increment(), 1);
    assert_eq!(increment(), 2);

    // FnOnce only: the call moves its captured String out.
    let message = String::from("Finished");
    let take_message = move || message;
    assert_eq!(take_message(), "Finished");
    // Uncommenting the next line should fail to compile.
    // let again = take_message();

    // move captures ownership but does not force a single call.
    let name = String::from("Ashish");
    let greet_owned = move || format!("Hello, {name}");
    assert_eq!(greet_owned(), "Hello, Ashish");
    assert_eq!(greet_owned(), "Hello, Ashish");

    let scores = vec![40, 50, 70];
    let passed_with_bonus: Vec<i32> = scores.iter().copied()
        .filter(|score| *score >= 50)
        .map(|score| score + bonus)
        .collect();
    assert_eq!(passed_with_bonus, vec![60, 80]);
    assert_eq!(scores, vec![40, 50, 70]);
    let total = passed_with_bonus.iter().copied().fold(0, |acc, n| acc + n);
    assert_eq!(total, 140);

    let mut iterator = scores.iter();
    assert_eq!(iterator.next(), Some(&40));
    assert_eq!(iterator.next(), Some(&50));
    assert_eq!(iterator.next(), Some(&70));
    assert_eq!(iterator.next(), None);

    let mut editable = vec![10, 20];
    for item in editable.iter_mut() {
        *item += 5;
    }
    assert_eq!(editable, vec![15, 25]);
    let sum: i32 = editable.into_iter().sum();
    assert_eq!(sum, 40);

    println!("Closure and iterator checks passed");
}
