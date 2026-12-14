using System;using System.IO;using System.Text;using System.Threading;using System.Globalization;
public static class BenchmarkFixture {
 public static void Main(){
  if(Environment.GetEnvironmentVariable("VALPROJECT_FIXTURE_CRASH")=="1"){
   Console.Error.WriteLine("jaxe: host GPU failure: device removed: invalid command (0x887A0006)");Environment.Exit(7);
  }
  var frames=Environment.GetEnvironmentVariable("VALPROJECT_BENCHMARK_CSV");
  var resources=Environment.GetEnvironmentVariable("VALPROJECT_PERF_CSV");
  if(String.IsNullOrEmpty(frames))Environment.Exit(8);
  using(var audit=new StreamWriter(Path.Combine(Path.GetDirectoryName(frames),"received-environment.txt"))){
   foreach(System.Collections.DictionaryEntry entry in Environment.GetEnvironmentVariables())
    if(entry.Key.ToString().StartsWith("JAXE_")||entry.Key.ToString().StartsWith("VALPROJECT_"))audit.WriteLine(entry.Key+"="+entry.Value);
  }
  var began=DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();
  using(var writer=new StreamWriter(frames,false,new UTF8Encoding(false))){
   writer.WriteLine("elapsed_ms,unix_ms,frame_us,draws");
   for(int i=1;i<=800;i++){
    int draws=i>100 && i%4==0 ? 600 : 2500;
    if(i>100 && i%19==0)draws=11;
    writer.WriteLine((i*100)+","+(began+i*100)+",100000,"+draws);
   }writer.Flush();
  }
  using(var writer=new StreamWriter(resources,false,new UTF8Encoding(false))){
   writer.WriteLine("unix_ms,process_cpu_pct,preparing_ms,ram_private_mb,vram_used_mb");
   for(int i=1;i<=80;i++)writer.WriteLine((began+i*1000)+",22.5,5.5,8192,4096");
  }
  Thread.Sleep(120000);
 }
}
