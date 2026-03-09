use lambda_runtime::{service_fn, LambdaEvent, Error};
use serde_json::{Value};

#[tokio::main]
async fn main() -> Result<(), Error> {
    lambda_runtime::run(service_fn(handler)).await?;
    Ok(())
}

async fn handler(event: LambdaEvent<Value>) -> Result<i64, Error> {
    let n: i64 = event.payload["n"].as_i64().unwrap_or(100000);
    let mut sum: i64 = 0;

    for i in 1..=n {
        if i % 3 == 0 || i % 5 == 0 {
            sum += i
        }
    }

    Ok(sum)
}