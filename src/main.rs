#[derive(Debug)]
pub struct Bintree<T>(Option<Box<BinData<T>>>);

#[derive(Debug)]
pub struct BinData<T>{
    data: T,
    left: Bintree<T>,
    right:Bintree<T>,
}

impl<T:PartialOrd> Bintree<T>{
    pub fn new() -> Self {
        Bintree(None)
    }

    pub fn add_sorted(&mut self, data:T){
        match self.0{
            Some(ref mut bd) => {
                if data < bd.data{
                    bd.left.add_sorted(data);
                } else{
                    bd.right.add_sorted(data);
                }
            }
            None => {
                self.0 = Some(Box::new(BinData{data,
                                            left:Bintree::new(),
                                            right : Bintree::new()
                }));
            }
        }
    }
}

fn main() {
    let mut t = Bintree::new();
    t.add_sorted(6);
    t.add_sorted(12);
    t.add_sorted(2);
    t.add_sorted(23);
    println!("t= {:?}",t);
}
