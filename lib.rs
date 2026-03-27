#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, 
    Address, Env, String, symbol_short, Symbol
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,           // Khóa lưu trữ địa chỉ Admin
    Cert(u64),       // Khóa lưu trữ Certificate dựa trên ID
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Certificate {
    pub student: Address,      // Địa chỉ ví sinh viên nhận bằng
    pub course_name: String,   // Tên khóa học/chứng chỉ
    pub issue_date: u64,       // Ngày cấp (lấy từ Ledger timestamp)
}

#[contract]
pub struct CertificateContract;

#[contractimpl]
impl CertificateContract {
    
    /// HÀM 1: KHỞI TẠO (INIT)
    /// Gọi hàm này NGAY SAU KHI DEPLOY thành công.
    /// Tham số 'admin': Dán địa chỉ ví G... của bạn vào đây.
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Contract da duoc khoi tao tu truoc!");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// HÀM 2: CẤP CHỨNG CHỈ (MINT)
    /// Chỉ Admin (đã thiết lập ở hàm init) mới có quyền gọi hàm này.
    pub fn mint(env: Env, student: Address, cert_id: u64, course_name: String) {
        // Lấy địa chỉ Admin từ bộ nhớ
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .expect("Chua cau hinh Admin. Hay goi ham init truoc.");
        
        // Yêu cầu xác thực chữ ký của Admin
        admin.require_auth();

        // Kiểm tra xem ID này đã tồn tại chưa (tránh trùng lặp bằng)
        if env.storage().persistent().has(&DataKey::Cert(cert_id)) {
            panic!("ID chung chi nay da ton tai!");
        }

        // Tạo dữ liệu chứng chỉ
        let certificate = Certificate {
            student: student.clone(),
            course_name,
            issue_date: env.ledger().timestamp(),
        };

        // Lưu vào Persistent Storage (bộ nhớ dài hạn)
        env.storage().persistent().set(&DataKey::Cert(cert_id), &certificate);

        // Bắn sự kiện ra ngoài để Frontend có thể đọc được
        env.events().publish(
            (symbol_short!("minted"), student),
            cert_id
        );
    }

    /// HÀM 3: KIỂM TRA BẰNG (QUERY)
    /// Ai cũng có thể gọi hàm này để kiểm tra thông tin bằng theo ID.
    pub fn get_cert(env: Env, cert_id: u64) -> Certificate {
        env.storage().persistent()
            .get(&DataKey::Cert(cert_id))
            .expect("Khong tim thay chung chi voi ID nay.")
    }

    /// HÀM 4: XEM ADMIN HIỆN TẠI
    pub fn get_admin(env: Env) -> Address {
        env.storage().instance()
            .get(&DataKey::Admin)
            .expect("Admin chua duoc thiet lap.")
    }
}
