# Báo Cáo / Tài Liệu: Smart Contract Quản Lý Chứng Chỉ (Certificate Contract)

<img width="1900" height="865" alt="image" src="https://github.com/user-attachments/assets/99c75648-3133-4f59-9347-58f06102ec57" />

Đây là tài liệu mô tả chi tiết cho Smart Contract quản lý chứng chỉ được viết bằng ngôn ngữ Rust, sử dụng **Soroban SDK** (dành cho mạng lưới Stellar). Contract này cho phép một tổ chức giáo dục (Admin) thực hiện việc cấp phát chứng chỉ số cho sinh viên, đảm bảo tính minh bạch và không thể giả mạo bằng cách lưu trữ dữ liệu trên blockchain kết hợp với IPFS.

---

## 🏗 Cấu Trúc Dữ Liệu (Data Structures)

### 1. `DataKey` (Khóa lưu trữ dữ liệu)
Được sử dụng làm key để truy xuất dữ liệu từ bộ nhớ của blockchain.
- `Admin`: Lưu địa chỉ ví của Quản trị viên (Trường học/Tổ chức cấp bằng). Quản trị viên này là người duy nhất có quyền cấp mới hoặc thu hồi chứng chỉ.
- `Cert(u64)`: Khóa lưu trữ thông tin của một chứng chỉ dựa trên ID duy nhất (kiểu `u64`).

### 2. `Certificate` (Struct Chứng chỉ)
Đây là cấu trúc thông tin chi tiết của một chứng chỉ được cấp:
- `student`: \`Address\` - Địa chỉ ví của sinh viên sở hữu chứng chỉ.
- `course_name`: \`String\` - Tên của khóa học.
- `cid`: \`String\` - Mã băm (Content Identifier) của IPFS chứa file chứng chỉ gốc (Ảnh/PDF).
- `issue_date`: \`u64\` - Dấu thời gian (Timestamp) lúc chứng chỉ được cấp.

---

## ⚙️ Các Chức Năng Chính (Functions)

Contract bao gồm 5 hàm chính để tương tác.

### 1. Hàm Khởi Tạo: `init`
- **Mục đích:** Thiết lập địa chỉ ví của người quản trị (Admin) lần đầu tiên cho mạng lưới.
- **Tham số:** 
  - `env`: \`Env\`
  - `admin`: \`Address\`
- **Ghi chú:** Contract sẽ kiểm tra nếu Admin đã được thiết lập. Nếu đã khởi tạo rồi, hợp đồng sẽ panic để ngăn chặn việc ghi đè thông tin Admin một cách bất hợp pháp.

### 2. Hàm Cấp Chứng Chỉ: `mint`
- **Mục đích:** Admin tạo ra một chứng chỉ mới và cấp cho sinh viên. Chỉ Admin mới có quyền gọi hàm này (được bảo vệ bằng `admin.require_auth()`).
- **Tham số:**
  - `student`: Địa chỉ ví của sinh viên.
  - `cert_id`: ID duy nhất của chứng chỉ (\`u64\`).
  - `course_name`: Tên khóa học.
  - `cid`: Mã hash IPFS (ví dụ: QmXoyp...) trỏ tới file gốc.
- **Ghi chú:** 
  - Nếu `cert_id` đã tồn tại, hàm sẽ panic để tránh cấp trùng lặp.
  - Ngày cấp (`issue_date`) được tự động lấy từ timestamp của Ledger.
  - Sau khi cấp thành công, hợp đồng sẽ phát ra một Event tên là `minted` kèm theo địa chỉ sinh viên và `cert_id`.

### 3. Hàm Thu Hồi Chứng Chỉ: `revoke`
- **Mục đích:** Xóa chứng chỉ khỏi blockchain nếu có sự nhầm lẫn hoặc học viên vi phạm kỷ luật. Tính năng này giúp tổ chức có quyền kiểm soát cuối cùng đối với nội dung/hiệu lực của bằng cấp.
- **Tham số:** 
  - `cert_id`: ID của chứng chỉ bị thu hồi.
- **Ghi chú:** 
  - Yêu cầu quyền admin gọi hàm. 
  - Nếu ID không tồn tại sẽ báo lỗi (panic).
  - Ngay sau khi xoá thành công, Contract sẽ phát ra một Event là `revoked`.

### 4. Hàm Tra Cứu: `get_cert`
- **Mục đích:** Bất kỳ ai cũng có thể truy vấn thông tin chi tiết của một chứng chỉ dựa vào `cert_id`.
- **Tham số:**
  - `cert_id`: ID của chứng chỉ.
- **Trả về:** Trả về đối tượng `Certificate` chứa các thông tin (sinh viên, khóa học, cid, ngày cấp).
- **Ghi chú:** Hàm gọi đọc dữ liệu công khai từ bộ nhớ.

### 5. Hàm Chuyển Quyền Quản Trị: `transfer_admin`
- **Mục đích:** Cho phép Admin hiện tại chuyển giao quyền điều hành hệ thống cho một địa chỉ ví (`Address`) khác.
- **Tham số:**
  - `new_admin`: Địa chỉ ví sẽ trở thành Admin mới.
- **Ghi chú:** Cần có chữ ký bảo mật từ Admin hiện tại.

---

## 📊 Nhật ký Sự kiện (Events)
Smart contract sẽ phát ra các sự kiện để DApp hiển thị ra UI thông tin theo thời gian thực:
- `minted`: Phát ra khi một bằng cấp mới đăng ký thành công.
- `revoked`: Phát ra khi một giấy phép bị thu hồi.
