use actix_web::{App, HttpResponse, HttpServer, Responder, post, web};
use std::fs::{self, OpenOptions};
use std::io::Write;

pub struct Route {
    pub register: fn(&mut web::ServiceConfig),
}
inventory::collect!(Route);

#[macro_export]
macro_rules! register {
    ($handler:ident) => {
        inventory::submit! { $crate::Route {register: |cfg| { cfg.service($handler); } } }
    };
}

#[post("/")]
async fn submit(req_body: String) -> std::io::Result<impl Responder> {
    fs::create_dir_all("data")?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("data/log.txt")?;

    writeln!(file, "{}", req_body.trim_end())?;

    Ok(HttpResponse::Ok())
}
register!(submit);

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new().configure(|cfg| {
            for r in inventory::iter::<Route> {
                (r.register)(cfg)
            }
        })
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
