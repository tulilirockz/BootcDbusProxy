use std::{error::Error, future::pending, process::Command};
use zbus::{connection, interface};

struct Base {
    count: u64,
}

#[interface(name = "io.github.tulilirockz.BootcDbusProxy")]
impl Base {
    // Can be `async` as well.
    // fn say_hello(&mut self, name: &str) -> String {
    //     self.count += 1;
    //     format!("Hello {}! I have been called {} times.", name, self.count)
    // }

    fn status(&mut self) -> String {
        let cmdout = Command::new("bootc")
            .args(["status", "--json"])
            .output()
            .expect("Failed calling bootc status");
        if !cmdout.status.success() {
            return "Failed calling bootc status".to_string();
        }
        let out2 =
            String::from_utf8(cmdout.stdout).expect("Failed turning bootc status into a string");
        println!("{out2}");
        out2
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let base = Base { count: 0 };
    let _conn = connection::Builder::system()?
        .name("io.github.tulilirockz.BootcDbusProxy")?
        .serve_at("/io/github/tulilirockz/BootcDbusProxy", base)?
        .build()
        .await?;

    // Do other things or go to wait forever
    pending::<()>().await;

    Ok(())
}
