struct Numero {
    valor: u64
}
impl Numero {
    //constructor
    fn new(valor: u64) -> Self {
        Numero {valor}
    }
    /*metodo para leer el objeto(&self) */
    fn es_par(&self) -> bool {
        if self.valor == 0 {
            false
        } else {
        self.valor % 2 == 0
        }
    }
    /*metodo para escribir el objeto (&mut self) */
    fn esmayor (&self, x:u64) -> bool {
        self.valor > x
    }
    //metodo que me ddevuelva la cantidad de digitos que tiene el valor
    fn canti(&self) -> u64{
        let mut i:u64=0;
        let mut valor: u64 = self.valor;
        while valor > 0 {
            i+=1;
            valor/=10;
        }
        i
    }
    /*metodo que devuelva la cantidad de digitos impares */
    fn cantimpa(&self) -> u64 {
        let mut i: u64 = 0;
        let mut valor: u64 = self.valor;
        while valor > 0 {
            if (valor % 10 ) % 2 != 0 {
                i += 1;
            }
            valor /= 10;
        }
        i
    }
    //metodo que devuelva la potencia propi, ej:
    //self.valor elevado a self.valor :4 elevado a 4
    /*fn potenciapro(&self) -> u64 {
        self.valor.pow(self.valor as u32)
    }
    */
    // metodo que devuelva la suma de los numeros naturales
    //del valor, incluido el valor, ej: self.valor = 5: 1+2+3+4+5
    fn sumanaturales(&self) -> u64 {
        let mut suma: u64 = 0;
        for i in 1..=self.valor {
            suma += i;
        }
        suma
    }
    //metodo que devuelva la cantidad de numeros que sean multiplos (divisores)
    //del valor, ej: self.valor = 15 = 3 (1 es multiplo de 15,
    //3 es multiplo de 15 y 5 es multiplo de 15)
    fn cantdiv(&self) -> u64 {
        let mut cantidad: u64 = 0;
        for i in 1..self.valor {
            if self.valor % i == 0 {
                cantidad += 1;
            }
        }
        cantidad
    }
    //1. Devolver la cantidad de números que sean múltiplo del valor, sin tomar en cuenta el valor, Ej: Valor = 15 - Devuelve 3 (1 es múltiplo de 15, el 3 y 5 son múltiplo de 15, por lo tanto, son 3 los números que son múltiplo de 15.) 
    fn cantmultiplos(&self) -> u64 {
        let mut cantidad: u64 = 0;
        for i in 1..self.valor {
            if self.valor % i == 0 {
                cantidad += 1;
            }
        }
        cantidad
    }
    //2. Invertir los dígitos del número
    fn invertir(&self) -> u64 {
        let mut valor:u64 = self.valor;
        let mut invertido:u64 = 0;
        while valor > 0 {
            invertido = invertido * 10 + valor % 10;
            valor = valor /10;
        }
        invertido
    }
    //3. Es capicua?
    fn es_capicua (&self) -> bool {
        self.valor == self.invertir()
    }
    //4. Raiz Digital (12345 - 1+ 2 + 3 + 4 + 5 = 15 - 1 + 5 = 6. Razi digital de 12345 = 6)
    fn raiz_digital(&self) -> u64 {
        let mut raiz:u64 = self.valor;
        let mut suma:u64 = 0;
        while raiz > 9 {
            while raiz > 0 {
                suma += raiz % 10;
                raiz /= 10;
            }
            raiz = suma;
            suma = 0;
        }
        raiz
    }
}



fn main() {
    //funcion main
    println!("================================");
    println!("NUMEROS");
    println!("================================");
    //crear instancia: n (objeto real)
    let n: Numero = Numero:: new(10005);
    println!("El valor de la instancia n es: {}", n.valor);
    println!("El valor de n es par?: {}", n.es_par()); 
    println!("El numero es mayor?: {}", n.esmayor(20));
    println!("La cantidad de digitos son: {}", n.canti());
    println!("La cantidad de digitos impares son: {}", n.cantimpa());
    //println!("La potencia del numero es: {}", n.potenciapro());
    println!("La suma de los numeros naturales es: {}", n.sumanaturales());
    println!("La cantidad de divisores es: {}", n.cantdiv());
    println!("La cantidad de múltiplos es: {}", n.cantmultiplos());
    println!("El numero invertido es: {}", n.invertir());
    println!("El valor es capicúa?: {}", n.es_capicua());
    println!("La raíz digital es: {}", n.raiz_digital());
}

