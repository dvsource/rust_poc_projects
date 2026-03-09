use reqwest;
use scraper::{Html, Selector};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // URL and form data
    let url = "https://omniscapp.slt.lk/slt/ext/api/BBVAS/GetDashboardVASBundles?subscriberID=94342204080";
    let form_data = [
        ("startDate", "2025-04-13"),
        ("endDate", "2025-04-19"),
        ("submit_button", "Submit"),
    ];

    // Make the POST request
    let client = reqwest::Client::new();
    let response = client
        .post(url)
        .form(&form_data)
        .send()
        .await?
        .text()
        .await?;

    // Parse the HTML
    let document = Html::parse_document(&response);

    // Selector for the first row's second column in the table body
    let row_selector = Selector::parse("tbody tr:nth-child(1) td:nth-child(2)").unwrap();

    // Extract the value
    if let Some(value) = document.select(&row_selector).next() {
        let extracted_value = value.text().collect::<Vec<_>>().join("").trim().to_string();
        println!("{}", extracted_value);
    } else {
        println!("Could not find the specified table cell");
    }

    Ok(())
}
