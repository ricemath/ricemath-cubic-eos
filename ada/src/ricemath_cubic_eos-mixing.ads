generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Mixing with SPARK_Mode => Off is
   --  SPARK_Mode is Off: mixing formulas use float arithmetic.
   type Mixture_Result
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case Kind is
         when Success =>
            Value : N.Mixture;

         when others =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Params_Result
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case Kind is
         when Success =>
            Value : N.Mix_Params;

         when others =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  Borrow components (Tc K, Pc Pa, omega dimensionless) and kij.
   --  Invalid_Input checks nonempty comps, tc, pc, omega, then kij:
   --  finite, < 1, symmetric, zero diagonal, empty or n*n entries.
   --  Caller arrays must remain alive and unchanged while Mix is in use.
   function New_Mixture
     (Model : Family; Comps : N.Component_View; Kij : N.Real_View)
      return Mixture_Result;
   --  Selected family, component view and n = component length; no errors.
   function Model (Mix : N.Mixture) return Family;
   function Components (Mix : N.Mixture) return N.Component_View;
   function Count (Mix : N.Mixture) return Natural;
   --  Dimensionless kij at zero-based i*n+j; zero outside table; no errors.
   function Kij (Mix : N.Mixture; I, J : Natural) return Real;
   --  Dimensionless A=a*p/(R*t)^2, B=b*p/(R*t). T K, P Pa.
   --  Unchecked finite positive t and p; overflow can give nonfinite values.
   function Reduced (Params : N.Mix_Params; T, P : Real) return N.Reduced;
   --  Normalize x. a=sum xi*xj*(1-kij)*si*sj; b=sum xi*bi;
   --  da/dT=2*sum xi*si'*sum xj*(1-kij)*sj, si=sqrt(ai).
   --  Units Pa m^6/mol^2, m^3/mol, Pa m^6/(mol^2 K); T in K.
   --  Invalid_Input checks x, positive finite t, work>=3*n, alpha root>0.
   --  No_Value: nonfinite output. Work holds si, si', sum xj*aij.
   function Mixture_Params
     (Mix : N.Mixture; X : N.Real_Array; T : Real; Work : in out N.Real_Array)
      return Params_Result;
   --  sum xi*xj*(1-kij)*(si''*sj+2*si'*sj'+si*sj'').
   --  Pa m^6/(mol^2 K^2); checks as Mixture_Params.
   --  Work holds si, si', si''; No_Value for nonfinite result.
   function Mixture_D2a_Dt2
     (Mix : N.Mixture; X : N.Real_Array; T : Real; Work : in out N.Real_Array)
      return N.Scalar_Result;
end Ricemath_Cubic_Eos.Mixing;
