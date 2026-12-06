use std::io;
use std::cmp::Ordering; //Karşılaştırma operasyonları çağırılır.

use rand::prelude::*; //rand' ın prelude modülünü projeye ekledik.
/* :: yol belirtir user/desktop gibi. Bir crate veya bir tipe ait metodu
böyle çağırırız.*/
fn main() {

    println!("Guess the number!");
    //random_range rand prelude sinde.
    //rand::rng sayı üreteci.
    let secret_number = rand::rng().random_range(1..2500);
    
    loop { /*loop ile döngüye alarak fonksiyonun sürekli çalışmasını 
        tahminden sonra durmamasını sağladık*/
        println!("Please input your guess");
        //let değişken oluşturmak için gerekli.
        let mut guess = String::new();

        //let x = 5 değiştirilemez.
        //let mut x = 5 x değeri değişebilir.

        io::stdin()
        /*read_line klavyeden gelen değeri okur,
        değişkene yazar.*/
        .read_line(&mut guess)
        .expect("Failed to read line");

        /*guess adında bi değişken olmasına rağmen guessi kullanabildik buna shadowing denir.
        bir değişkenin türünü değiştirmek istediğimizde (veya shadowing ilerde gelcez)
        rust aynı değişkeni kullanmamıza olanak tanır.*/
        /*trim metodu sayıya dönüşüm sırasında whitespaceleri ortadan kaldırır.
        değişkenden sonra : değişim yapacağımızı belirtir. u32, i32 gibi döüşecek sayı
        türünün belirtilmesi gereklidir. parse mantıksal olarak sayıya dönüşebilen
        ifadeler üzerinde çalışır. emoji vs dönüştürmez. */
        /*Kullanıcı sayı yerine metin girdiğinde yok saydık. bunun için yine dallanma
        match kullandık. parse result türü döndürür ve bunlar OK ve Errdir. Ok dönerse
        atadığımız numarayı döndürmesini err dönerse de devam etmesini söylemiş oluk */
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num , Err(_) => continue, // _ catch all yani her şeyi yakala demek.
        };

        println!("You guessed: {guess}");
        //cmp karşılaştırma yapar.
        match guess.cmp(&secret_number) {
            //Standart karşılaştırma.
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => { println!("You Wİn!!!"); break; 
            }/*break ekleyerek döngüyü equal olduğunda kırılmasını sağladık 
            ama dikkat equalın işaretinden sonrasını süslü paranteze aldık. */
        }    
    }
    

}
