use  serde;

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone)]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub completed: bool,
}