// src/lib.rs
mod network;
mod encoder;

pub async fn start_video_call(ticket: String) {
    let net = network::VideoNetwork::new().await.unwrap();
    
    // إذا كان لدينا تذكرة، نتصل بالطرف الآخر
    if !ticket.is_empty() {
        // منطق الاتصال بالطرف الآخر وإرسال الفيديو
    } else {
        // منطق انتظار مكالمة (السيرفر)
        net.accept_calls().await.unwrap();
    }
}
