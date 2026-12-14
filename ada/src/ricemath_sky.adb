package body Ricemath_Sky
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function Invalid (Name, Reason : String) return Error is
     (Kind   => Invalid_Input,
      Name   => To_Text (Name),
      Reason => To_Text (Reason));

   function No_Value_Error (Reason : String) return Error
   is (Kind => No_Value, Why => To_Text (Reason));

   function No_Convergence_Error (Reason : String) return Error
   is (Kind => No_Convergence, Why => To_Text (Reason));

   function Error_Text (E : Error) return String is
   begin
      case E.Kind is
         when Ok =>
            return "ok";

         when Invalid_Input =>
            return "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when No_Value =>
            return "no value: " & Image (E.Why);

         when No_Convergence =>
            return "no convergence: " & Image (E.Why);
      end case;
   end Error_Text;

end Ricemath_Sky;
