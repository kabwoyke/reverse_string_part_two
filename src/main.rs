fn main() {
    println!("{}" , reverse_str("hello"));
}


fn reverse_str(s:&str) -> String {

   let mut final_str = String::new();

   for (i , item) in s.chars().enumerate() {

    final_str = format!("{}{}", item , final_str);

   }
   final_str
}