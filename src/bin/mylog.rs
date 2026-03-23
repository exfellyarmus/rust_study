// 필요한 도구들(모듈)을 불러옵니다.
use std::fs::{self, OpenOptions}; // 파일 조작 및 옵션 설정을 위해 사용
use std::io::{self, Write, BufRead, BufReader}; // 입출력, 한 줄 읽기, 파일 쓰기를 위해 사용
use std::time::SystemTime; // 현재 시간을 가져오기 위해 사용

fn main() {
    // 프로그램 시작 시 안내 문구를 출력합니다.
    println!("--- [My Log System] ---");
    println!("명령어: log add (추가), log list (목록), exit (종료)");

    // 프로그램이 계속 돌아가도록 무한 루프를 만듭니다.
    loop {
        // 입력을 받기 위해 빈 문자열 변수를 만듭니다. (사용자 명령어용)
        let mut cmd = String::new();
        
        // 터미널에서 한 줄을 읽어 cmd 변수에 넣습니다.
        io::stdin().read_line(&mut cmd).expect("명령어 읽기 실패");
        
        // 입력받은 글자 양옆의 공백과 엔터(\n)를 제거합니다.
        let cmd = cmd.trim();

        // 입력받은 명령어에 따라 다른 행동을 합니다.
        match cmd {
            "log add" => {
                // 로그 내용을 입력받을 변수를 만듭니다.
                println!("로그 내용을 입력하세요:");
                let mut msg = String::new();
                io::stdin().read_line(&mut msg).expect("내용 읽기 실패");
                
                // 입력받은 내용에서 엔터를 제거하고 저장 함수로 보냅니다.
                save_log(msg.trim());
            }
            "log list" => {
                // 저장된 로그를 보여주는 함수를 실행합니다.
                show_logs();
            }
            "exit" => {
                // 루프를 빠져나와 프로그램을 종료합니다.
                println!("프로그램을 종료합니다.");
                break;
            }
            // 그 외의 명령어를 입력했을 때 처리입니다.
            _ => println!("알 수 없는 명령어입니다. 다시 입력해주세요."),
        }
    }
}

// 로그를 파일에 저장하는 함수입니다.
fn save_log(text: &str) {
    // 파일을 엽니다. (없으면 만들고, 있으면 내용 끝에 덧붙이는 옵션)
    let mut file = OpenOptions::new()
        .create(true) // 파일이 없으면 새로 생성
        .append(true) // 기존 내용 뒤에 추가
        .open("log.txt") // 파일 이름은 log.txt
        .expect("파일 열기 실패");

    // 현재 시간을 '초' 단위 숫자로 가져옵니다. (1970년부터 흐른 시간)
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("시간 측정 실패")
        .as_secs();

    // 파일에 [시간] 내용 형식으로 한 줄을 씁니다.
    writeln!(file, "[{}] {}", now, text).expect("쓰기 실패");
    println!("로그가 성공적으로 저장되었습니다!");
}

// 저장된 로그들을 읽어서 출력하는 함수입니다.
fn show_logs() {
    // log.txt 파일을 읽기 모드로 엽니다.
    match fs::File::open("log.txt") {
        // 파일이 성공적으로 열렸다면 (Ok)
        Ok(file) => {
            // 파일을 한 줄씩 효율적으로 읽기 위해 버퍼 리더를 만듭니다.
            let reader = BufReader::new(file);
            // 파일의 모든 줄을 하나씩 꺼내서 출력합니다.
            for line in reader.lines() {
                println!("{}", line.expect("줄 읽기 실패"));
            }
        }
        // 파일이 없다면 (Err) 에러 대신 메시지를 띄웁니다.
        Err(_) => println!("저장된 로그가 없습니다. 먼저 log add를 해보세요."),
    }
}