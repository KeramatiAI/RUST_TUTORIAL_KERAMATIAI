// Declare a Trait
trait some_trait {
    //abstract or method which is empty
    fn method1(&self);
    // this is already implemented , this is free
    fn method2(&self){
        //some contents of method2
    }
}
// Traits can contain concrete methods (methods with body) or abstract methods (methods without a body). Use a concrete method if the method definition will be shared by all structures implementing the Trait. However, a structure can choose to override a function defined by the trait.
//
// Use abstract methods if the method definition varies for the implementing structures.