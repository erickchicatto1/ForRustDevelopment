  // Functions
  let mut integers = vec![1, 2, 3, 4, 5];

  for i in integers.iter() {

      if (isEven(i)) {
          println!("{} is even", i);
      }

      if (isOdd(i)) {
          println!("{} is odd", i);
      }

      if (isPrime(i)) {
          println!("{} is prime", i);
      }

      println!("{}", i);
  }
