fn main () {
    for i in 1..=50 {
        if i%3 ==0 && i%5==0 {
                println!("FizzBuzz");
                //15의 배수에 FizzBuzz 출력
        } else if i%3 == 0 {
            println!("Fizz");
            //3의 배수에 Fizz 출력
        } else if i%5==0 {
            println!("Buzz");
            //5의 배수에 Buzz 출력
        } else {
            println!("{}",i);
            //15,3,5의 배수가 다 아니면 그 수 출력
        }
    }
}