//fn main(){
//    let var1: i32 = 12;
 //   let var2: i32 = 9;
//    let var3: i32 = 2.2;
//    let var1: i32 = var as f32;
 //   let resp = var1 + var3;
 //   println!("resposta ={}",resp)
//}

//fn main(){
 //   println! ("0-sair/n1-Cadastro/n2-Editar");
   // println!("Escolha uma opcao: ");
    //let opcao: i32= 2;
    //if opcao==1{
   //     println!("Cadastrando Usuario");
 //   }else if opcao==2{
 //       println!("Editando Ficha");
  //  }else if opcao==0{
 //       println!("Saindo...");
//    }else{
//        println!("Opcao invalida");
//}

fn main(){
    println! ("0-Sair\n1-Cardapio\n2-Carrinho\n3-Pagamento");
    println!("Escolha uma opcao: ");
    let opcao: i32= 3;
    if opcao==1{
        println!("montrando cardapio");
    }else if opcao==2{
        println!("mostrando carrinho");
    }else if opcao==3{
        println!("area de pagamento");
    }else if opcao==0{
        println!("Saindo...");
   }else{
       println!("Opcao invalida");
    }
}    