--  Sky position and event functions. This unit holds the version and the
--  error value. An error is a value, not an exception.
package Ricemath_Sky
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.2";

   Max_Text : constant := 96;

   --  A short text with a fixed upper bound.
   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   is (T.Data (1 .. T.Length));

   --  The kinds of the Rust Error enum, with Ok for no error.
   type Error_Kind is (Ok, Invalid_Input, No_Value, No_Convergence);

   type Error (Kind : Error_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when No_Value | No_Convergence =>
            Why : Text;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   function No_Convergence_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The text of the Rust Display of the error.
   function Error_Text (E : Error) return String
   with
     Pre  => E.Kind /= Ok,
     Post => Error_Text'Result'Length > 0;

end Ricemath_Sky;
