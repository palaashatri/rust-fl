import java.awt.*; import java.awt.font.*; import java.awt.geom.*; import java.awt.image.*; import java.io.*;
/** args: font files, or names of installed fonts. Prints widths of chars and font metrics. */
public class C { public static void main(String[] a) throws Exception { PrintWriter o=new PrintWriter(new OutputStreamWriter(new FileOutputStream(a[0]),"UTF-8"));
 for(int i=1;i<a.length;i++) { File file=new File(a[i]); Font base=file.isFile()?Font.createFont(Font.TRUETYPE_FONT,file):null;
  for(int st=0;st<(base!=null?1:2);st++) for(int sz:new int[]{9,11,12,13,14,15,17,20,26}) for(int aa=0;aa<3;aa++) for(double sc:new double[]{1,1.5,2}) {
   Font f=base!=null?base.deriveFont((float)sz):new Font(a[i],st,sz);
   Object h=aa==0?RenderingHints.VALUE_TEXT_ANTIALIAS_ON:aa==1?RenderingHints.VALUE_TEXT_ANTIALIAS_LCD_HRGB:RenderingHints.VALUE_TEXT_ANTIALIAS_OFF;
   BufferedImage im=new BufferedImage(10,10,1); Graphics2D g=im.createGraphics(); g.scale(sc,sc); g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,h); FontMetrics m=g.getFontMetrics(f);
   StringBuilder b=new StringBuilder(); FontRenderContext c=g.getFontRenderContext();
   for(char ch=32;ch<384;ch++) if((ch<127||ch>160)&&ch!=173) { if(b.length()>0)b.append(','); b.append(f.canDisplay(ch)?""+(float)f.getStringBounds(""+ch,c).getWidth():"-"); }
   o.println(a[i]+"\t"+st+"\t"+sz+"\t"+aa+"\t"+sc+"\t"+m.getAscent()+" "+m.getDescent()+" "+m.getLeading()+"\t"+m.stringWidth("The quick brown fox")+"\t"+b); } }
 o.close(); }}
