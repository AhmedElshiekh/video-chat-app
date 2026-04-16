
use iroh::{Endpoint, SecretKey, NodeAddr};
use iroh::endpoint::RelayMode;
use anyhow::Result;
use futures_util::StreamExt;
use std::sync::Arc;

pub struct VideoNetwork {
    pub endpoint: Endpoint,
}

impl VideoNetwork {
    pub async fn new() -> Result<Self> {
        let secret_key = SecretKey::generate();
        
        // بناء الـ Endpoint بأسلوب 2026
        let endpoint = Endpoint::builder()
            .secret_key(secret_key)
            .relay_mode(RelayMode::Default)
            .bind() // يرتبط تلقائياً بأفضل منفذ متاح
            .await?;

        // التأكد من أن الجهاز "أونلاين" ومرتبط بسيرفر Relay
        endpoint.online().await?;
        
        Ok(Self { endpoint })
    }

    pub async fn get_my_ticket(&self) -> Result<String> {
        let addr = self.endpoint.node_addr().await?;
        // تحويل العنوان إلى صيغة نصية سهلة للمشاركة
        Ok(serde_json::to_string(&addr)?)
    }

    pub async fn connect_to_peer(&self, ticket: String) -> Result<()> {
        let remote_addr: NodeAddr = serde_json::from_str(&ticket)?;
        println!("🚀 محاولة الاتصال بـ: {}", remote_addr.node_id);
        
        let connection = self.endpoint.connect(remote_addr, b"video_proto").await?;
        println!("✅ تم الاتصال بنجاح!");
        
        // هنا نفتح المجرى لإرسال الفيديو
        let (mut send, _recv) = connection.open_bi().await?;
        // سيتم استدعاء منطق الإرسال هنا
        Ok(())
    }

    pub async fn listen_for_calls(&self) -> Result<()> {
        println!("📡 الهاتف مستعد لاستقبال مكالمات فيديو...");
        let mut incoming = self.endpoint.accept();
        
        while let Some(connecting) = incoming.next().await {
            let connection = connecting.await?;
            let node_id = connection.remote_node_id()?;
            println!("🔔 اتصال وارد من: {}", node_id);

            tokio::spawn(async move {
                if let Ok((_send, mut recv)) = connection.accept_bi().await {
                    while let Ok(Some(data)) = recv.read_chunk(65536, false).await {
                        println!("📦 استلمنا فيديو بحجم: {} بايت", data.len());
                        // هنا نرسل البيانات لـ Flutter للعرض
                    }
                }
            });
        }
        Ok(())
    }
}
