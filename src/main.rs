mod network;
mod video_controller;

use network::VideoNetwork;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    println!("--- نظام Iroh P2P Video v0.99 ---");

    let net = VideoNetwork::new().await?;
    let ticket = net.get_my_ticket().await?;
    
    println!("🆔 معرف جهازك: {}", net.endpoint.node_id());
    println!("🎫 تذكرتك (شاركها للاتصال بك):\n{}", ticket);

    // تشغيل الاستقبال
    net.listen_for_calls().await?;

    Ok(())
}
