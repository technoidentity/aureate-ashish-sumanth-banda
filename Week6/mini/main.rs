struct StudySession {
    topic: String,
    planned_minutes: u32,
    completed: bool,
}
fn main() {
    let session = StudySession {
        topic: String::from("SQLx basics"),
        planned_minutes: 0,
        completed: false,
    };
    match validate_session(&session){
        Ok(())=>println!("Session is valid"),
        Err(message)=>println!("Invalid session:{}",message),
    }

    println!("Topic: {}", session.topic);
}

fn validate_session(session: &StudySession) -> Result<(), String> {    
    if session.planned_minutes == 0 {
        return Err(String::from("Planned minutes must be at least 1"));
    }
    if session.topic.trim().is_empty(){
        return Err(String::from("Topic must not be blank"));
    }
    Ok(())
}