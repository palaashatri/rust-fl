import java.awt.*; import java.awt.font.*; import java.awt.geom.*; import java.io.*;
public class W { public static void main(String[] a) throws Exception { PrintWriter o=new PrintWriter(new OutputStreamWriter(new FileOutputStream("w_java.txt"),"UTF-8"));
 String[] ts={"Enabled","Disabled","Not editable disabled","Selected","JFormattedTextField:","Basic Components","Themes:","FlatLaf Light (F1)","Leading/trailing icons:","WAVE To AV","iiiiiiiiii","mmmmmmmmmm","The quick brown fox jumps over the lazy dog","0123456789","right-to-left","H"};
 for(String fam:a) for(int st=0;st<2;st++) for(int sz:new int[]{11,12,13,15,20}) { Font f=new Font(fam,st,sz);
  for(Object aa:new Object[]{RenderingHints.VALUE_TEXT_ANTIALIAS_ON,RenderingHints.VALUE_TEXT_ANTIALIAS_LCD_HRGB}) for(double sc:new double[]{1,2}) {
   FontRenderContext c=new FontRenderContext(AffineTransform.getScaleInstance(sc,sc),aa,RenderingHints.VALUE_FRACTIONALMETRICS_OFF);
   for(String t:ts) o.println("T\t"+fam+"\t"+st+"\t"+sz+"\t"+t+"\t"+f.getStringBounds(t,c).getWidth()+"\t"+(aa==RenderingHints.VALUE_TEXT_ANTIALIAS_ON?"aa":"lcd")+"\t"+sc+"\t"+f.getFontName()); } }
 o.close(); }}
