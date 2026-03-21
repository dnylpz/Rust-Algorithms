use rand::Rng;

fn generate_random_numbers(amount: i32) -> Vec<i32> {
    let mut result = vec![];
    for _ in 0..amount {
        result.push(rand::thread_rng().gen_range(0..100));
    }
    result
}
#[derive(Debug)]
struct Heap {
    data: Vec<i32>,
    size: usize
}

impl Default for Heap {
    fn default() -> Self {
        Self { data: vec![], size: 0 }
    }
}

////       0 
///    1   -     2
//  3  -  4    5 - 6
//7 - 8 9 - 10

impl Heap {

    pub fn new(data: Vec<i32>) -> Self {
        let mut res = Self::default();
        for i in data {
            res.insert(i)
        }
        res
    }
    
    pub fn insert(&mut self, mut data: i32) {
        println!("self {:?}, data {}", self, data);
        let mut hi = self.size;
        let mut parent: usize;
        if self.size == 0 || data >= self.data[hi-1] {
            self.data.push(data);
            self.size += 1;
            return;
        }else {
            while hi > 0 {
                if hi % 2 == 0 { 
                    parent = (hi - 2) / 2
                }else {
                    parent = (hi - 1) / 2 
                }
                if data <  self.data[parent] {
                    hi  = parent;
                } else {
                    //parent is smaller, check if goes left or right
                    let left = (parent * 2) + 1;
                    if left >= self.size || left +1 >= self.size {
                        self.data.push(data);
                        self.size +=1;
                        return;
                    }
                    if data > self.data[left] {
                        let new_data = self.data[left+1];
                        self.data[left+1] = data;
                        data = new_data
                    }else {
                        let new_data = self.data[left];
                        self.data[left] = data;
                        data = new_data
                    }
                }
            }
            if data <= self.data[0] {
                let new_data = self.data[0];
                self.data[0] = data;
                self.insert(new_data);
            }
        }

    }
}

fn main() {
    let numbers = generate_random_numbers(5);
    println!("{:?}", numbers);
    let ordered = Heap::new(numbers);
    println!("{:?}", ordered);

}