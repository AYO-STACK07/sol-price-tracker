use reqwest;
use serde::Deserialize;
#[derive(Deserialize,Debug)]
struct Solana{
    solana: Sol,
}
#[derive(Deserialize,Debug)]
struct Sol{
    usd: f64,
}
#[tokio::main]
async fn main() {
    let api_key = "CG-iHxdXaqBJCZ1i6CxhjU1RC7x";
    let coin = std::env::args().nth(1).unwrap_or_else(||"_SOL".to_string());
    let url = format!("https://api.coingecko.com/api/v3/simple/price?ids=solana&vs_currencies=usd");

    if let Ok(response) = reqwest::get(&url).await{
        if let Ok(data) = response.json::<Solana>().await {
          println!("Sol price is {}:", data.solana.usd);  
        } else{
            println!("failed");
        }
    } else{
        println!("failed");
    }
}