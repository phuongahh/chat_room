use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").expect("Không thể bind vào cổng 8080");
    println!("Server phòng chat đôi đang chạy tại cổng 8080...");

    // 1. Đón Client thứ nhất
    println!("Đang đợi Người thứ 1 kết nối...");
    let (mut stream1, addr1) = listener.accept().expect("Lỗi kết nối Người 1");
    println!("Anhem 1 đã vào phòng từ địa chỉ: {}", addr1);
    let _ = stream1.write_all(b"Welcome! Ban la Nguoi thu 1. Dang doi nguoi thu 2 vao phong...\n");

    // 2. Đón Client thứ hai (Lúc này Người 1 phải ngồi đợi ở dòng lệnh này)
    println!("Đang đợi Người thứ 2 kết nối...");
    let (mut stream2, addr2) = listener.accept().expect("Lỗi kết nối Người 2");
    println!("Anhem 2 đã vào phòng từ địa chỉ: {}", addr2);
    let _ = stream2.write_all(b"Welcome! Ban la Nguoi thu 2. Phong chat doi bat dau!\n");
    let _ = stream1.write_all(b"Nguoi thu 2 da vao! Bat dau chat nao.\n");
    stream1
        .set_nonblocking(true)
        .expect("Không thể đặt non-blocking cho Người 1");
    stream2
        .set_nonblocking(true)
        .expect("Không thể đặt non-blocking cho Người 2");
    println!("--- PHÒNG CHAT ĐANG HOẠT ĐỘNG ---");

    // Tạo 2 bộ đệm riêng cho 2 máy
    let mut buffer1 = [0; 512];
    let mut buffer2 = [0; 512];

    loop {
        // --- PHẦN A: ĐỌC TỪ NGƯỜI 1 VÀ BẮN SANG NGƯỜI 2 ---
        match stream1.read(&mut buffer1) {
            Ok(0) => {
                println!("Người 1 đã rời phòng. Giải tán!");
                let _ = stream2.write_all(b"Doi phuong da roi phong. Ngat ket noi!\n");
                let _ = stream2.flush();
                break;
            }
            Ok(bytes_read) => {
                let message = &buffer1[..bytes_read];
                if let Ok(text) = std::str::from_utf8(message) {
                    let phan_hoi: String = format!("Client 1: {}\n", text);
                    if let Err(e) = stream2.write_all(phan_hoi.as_bytes()) {
                        eprintln!("Lỗi gửi sang Người 2: {}", e);
                    }
                    let _ = stream2.flush();
                    let _ = stream2.flush();
                }
                // 🛠️ VIẾT CODE CỦA BẠN TẠI ĐÂY:
                // Hãy dùng `stream2.write_all` để gửi mảng `message` này sang cho Người 2.
                // Đừng quên gọi `.flush()` cho stream2 nhé.
            }
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                // Lỗi WouldBlock nghĩa là "Hiện tại Người 1 không gõ gì cả".
                // Chúng ta lẳng lặng bỏ qua để đi xuống kiểm tra Người 2.
            }
            Err(e) => {
                eprintln!("Lỗi đọc từ Người 1: {}", e);
                break;
            }
        }

        // --- PHẦN B: ĐỌC TỪ NGƯỜI 2 VÀ BẮN SANG NGƯỜI 1 ---
        match stream2.read(&mut buffer2) {
            Ok(0) => {
                println!("Người 2 đã rời phòng. Giải tán!");
                let _ = stream1.write_all(b"Doi phuong da roi phong. Ngat ket noi!\n");
                break;
            }
            Ok(bytes_read) => {
                let message = &buffer2[..bytes_read];
                if let Ok(text) = std::str::from_utf8(message) {
                    let phan_hoi: String = format!("Client 2: {}\n", text);
                    if let Err(e) = stream1.write_all(phan_hoi.as_bytes()) {
                        eprintln!("Lỗi gửi sang Người 1: {}", e);
                    }
                    let _ = stream1.flush();
                }
                // 🛠️ VIẾT CODE CỦA BẠN TẠI ĐÂY:
                // Hãy dùng `stream1.write_all` để gửi mảng `message` này ngược lại cho Người 1.
                // Đừng quên gọi `.flush()` cho stream1 nhé.
            }
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                // Người 2 cũng đang im lặng, bỏ qua.
            }
            Err(e) => {
                eprintln!("Lỗi đọc từ Người 2: {}", e);
                break;
            }
        }

        // Ngủ đông 50 mili giây để CPU không bị quá tải (Chạy loop trống liên tục sẽ làm CPU nhảy lên 100%)
        sleep(Duration::from_millis(50));
    }
}
