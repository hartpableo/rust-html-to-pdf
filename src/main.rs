use std::{env, path::Path, process};

use html2pdf::{BrowserOptions, PaperSize, PdfOptions, WaitFor, html_to_pdf};

#[tokio::main]
async fn main() -> Result<(), html2pdf::Error> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Not enough arguments");
        process::exit(1);
    }

    let html_file = match Path::new(&args[1]).canonicalize() {
        Ok(path) => path,
        Err(_) => {
            println!("File not found");
            process::exit(1);
        }
    };

    let output_file = if let Some(custom_file_name) = &args.get(2) {
        custom_file_name.to_string()
    } else {
        format!(
            "{}.pdf",
            &html_file
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output")
        )
    };

    html_to_pdf(
        &html_file,
        &output_file,
        PdfOptions {
            paper: Some(PaperSize::A4),
            print_background: true,
            ..PdfOptions::default()
        },
        BrowserOptions {
            wait_for: WaitFor::NetworkIdle,
            ..BrowserOptions::default()
        },
    )
    .await
}
