using System;using System.IO;using System.Diagnostics;using System.Threading;
public static class SessionFixture {
 public static void Main(){
  var dir=Environment.GetEnvironmentVariable("VALPROJECT_SESSION_DIR");
  var mode=Environment.GetEnvironmentVariable("VALPROJECT_SESSION_FIXTURE")??"saved";
  File.WriteAllText(Path.Combine(dir,"ready.txt"),"1\n"+Process.GetCurrentProcess().Id+"\n");
  string last="";var clock=Stopwatch.StartNew();
  while(clock.Elapsed.TotalSeconds<150){
   var file=Path.Combine(dir,"request.txt");
   if(File.Exists(file)){
    var lines=File.ReadAllLines(file);
    if(lines.Length==2&&lines[0]=="save-and-close"&&lines[1]!=last){
     last=lines[1];
     if(mode=="saved")File.WriteAllText(Path.Combine(dir,"fixture-save-written.txt"),last);
     File.WriteAllText(Path.Combine(dir,"response.tmp"),mode+"\n"+last+"\n");
     File.Move(Path.Combine(dir,"response.tmp"),Path.Combine(dir,"response.txt"));
     if(mode=="saved"){Thread.Sleep(250);return;}
    }
   }
   Thread.Sleep(50);
  }
 }
}
