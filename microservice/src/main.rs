pub mod user_service {
    tonic::include_proto!("user_service");
}

use tokio::sync::{Mutex, OnceCell};
use tonic::{Request, Response, Status, transport::Server};

use crate::user_service::{
    CreateUserPayload, CreateUserResponse, user_service_server::UserServiceServer,
};

static ID: OnceCell<Mutex<i32>> = OnceCell::const_new();

#[tokio::main(flavor = "current_thread")]
async fn main() {
    ID.set(Mutex::new(0)).unwrap();

    let user_service = UserService::default();

    println!("UserService running on port 50051");

    Server::builder()
        .add_service(UserServiceServer::new(user_service))
        .serve("0.0.0.0:50051".parse().unwrap())
        .await
        .unwrap();
}

#[derive(Default)]
pub struct UserService;

#[tonic::async_trait]
impl user_service::user_service_server::UserService for UserService {
    async fn create_user(
        &self,
        _payload: Request<CreateUserPayload>,
    ) -> Result<Response<CreateUserResponse>, Status> {
        let mutex = ID.get().unwrap();

        let mut id = mutex.lock().await;

        *id += 1;

        Ok(Response::new(CreateUserResponse { id: *id }))
    }
}
